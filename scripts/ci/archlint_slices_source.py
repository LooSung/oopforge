"""S3 and S4 of `archlint.py slices`: the rules that read a feature crate's `.rs` files under src/.

archlint_slices.py passes each file of a feature crate as `code_only` text. An
item's module is its file's (`lib.rs` is the crate root, `app.rs` and
`app/mod.rs` are `app`, `app/x.rs` is `app::x`) plus the inline `mod x { }`
blocks around it. Neither rule reads `src/app/db.rs` or `src/app/db/`; S3 also
skips an inline `mod db { }` of app, which S4 reads. This is the reading of
`db_items` in the reference's `crates/server/tests/slices/db_items.rs`.

S3 db-visibility. Only items at module level count, not ones in a `fn`,
`impl`, or macro body. A visibility reaches outside `app` when it is plain
`pub`, or names a module that is not `app` or below it: `pub(crate)` and
`pub(in crate)` always; `pub(super)`, `pub(self)`, `pub(in path)`, and no
`pub` at all by the item's own module. So `pub(super)` counts at the top of the
app root and not in `app/x.rs`, and a private `use` counts in src/lib.rs only.
Reported, naming the module or path:
  - `mod db` outside the app module tree, at any visibility and depth:
    `declares mod <module> outside app`;
  - `mod db` under app with any `pub` in the app root, or below it with a
    visibility that reaches outside app: `declares mod <module> with '<vis>'`;
  - in src/lib.rs or a file of app, a `use` or `type` whose visibility reaches
    outside app and that names a path to `app::db`:
    `re-exports <path> with '<vis> use|type'`. A `use` may name the module
    itself (`pub use db;`, `self::db as leaked`, `super::db::X`,
    `crate::app::{db::X}`, `db::*`); a `type` names a path through it
    (`db::Store`, in generics and fn-pointer signatures too), read to its `;`
    outside brackets (`[u8; 4]`). In a module under app, a path whose first
    segment is `db` names `app::db`, as `use super::db;` makes it; so a
    child `mod db` of `app/x.rs` named as `db::X` counts too. A lifetime,
    parameter, or field named `db` without `::` is not a path, nor is one
    through another crate (`store::db::Db`, `::db::Pool`).
S4 sql-outside-db. `sqlx` as any segment of a path or `use` tree
(`store::sqlx::query`), or after `extern crate`: `names sqlx`. A dependency
key that renames it only as a path's first segment (after an optional leading
`::`) outside `use` statements, or the root of a `use` tree:
`names sqlx as '<key>'`. `x.sqlx::<T>()`, `foo::key::x`, and
`use a::{key::x}` are not. Only src/ is read.
Pure stdlib.
"""
import re

import archlint_rust

VISIBILITY = r"(?<![\w])(?:(pub\b(?:\s*\(([^)]*)\))?)\s*)?"
MOD_DB = re.compile(VISIBILITY + r"mod\s+(?:r#)?db\s*[;{]")
PATH_ITEM = re.compile(VISIBILITY + r"(use|type)\b")
PATH = re.compile(r"(?<![\w'])(?:::\s*)?(?:r#)?[A-Za-z_]\w*(?:\s*::\s*(?:r#)?[A-Za-z_]\w*)*")
USE = re.compile(r"\buse\b(?!\s*<)([^;]*);")
SQLX = re.compile(r"(?<![\w.])sqlx\s*::|\bextern\s+crate\s+sqlx\b")
RE_EXPORTING = ("src/lib.rs", "src/app.rs")
DB = ["app", "db"]


def in_db(rel):
    return rel == "src/app/db.rs" or rel.startswith("src/app/db/")


def _file_module(rel):
    parts = rel[len("src/"):-len(".rs")].split("/")
    return [] if parts == ["lib"] else parts[:-1] if parts[-1] == "mod" else parts


def _outer_module(rel, code, index):
    return _file_module(rel) + archlint_rust.inline_modules(code, index)


def _item_module(rel, code, index):
    """The module of an item at index; None when it is not at module level (in a fn, impl, or macro body)."""
    inline = archlint_rust.inline_modules(code, index)
    before = code[:index].rstrip()
    blocks = code.count("{", 0, index) - code.count("}", 0, index)
    at_module_level = blocks == len(inline) and (not before or before[-1] in ";{}]")
    return _file_module(rel) + inline if at_module_level else None


def _resolve(segments, module):
    """The crate-absolute path a path names from module; None for `::name`, another crate's root."""
    if segments[0] == "":
        return None
    scope = [] if segments[0] == "crate" else list(module)
    rest = segments[1:] if segments[0] in ("crate", "self") else segments
    while rest and rest[0] == "super" and scope:
        scope, rest = scope[:-1], rest[1:]
    return scope + rest


def _outside_app(found, module):
    """True when the item's visibility (groups 1 and 2 of found) names a module that is not app or below it."""
    visibility, restriction = found.group(1), found.group(2)
    if visibility and restriction is None:
        return True
    words = re.sub(r"^\s*in\s+|\s+|r#", "", restriction).split("::") if visibility else ["self"]
    scope = _resolve(words, module)
    return scope is None or scope[:1] != ["app"]


def _shown(visibility):
    return " ".join(visibility.split())


def _exposes_mod_db(found, module):
    """Any `pub` on a `mod db` in the app root; below it, a visibility that reaches outside app."""
    return bool(found.group(1)) and module[:2] != DB and (module == ["app"] or _outside_app(found, module))


def _mod_db(shown, rel, code):
    out = []
    for found in MOD_DB.finditer(code):
        outer, module = _outer_module(rel, code, found.start()), _item_module(rel, code, found.start())
        if outer[:1] != ["app"]:
            out.append(f"S3 db-visibility: {shown} declares mod {'::'.join(outer + ['db'])} outside app")
        elif module is not None and _exposes_mod_db(found, module):
            out.append(f"S3 db-visibility: {shown} declares mod {'::'.join(module + ['db'])} with '{_shown(found.group(1))}'")
    return out


def _item_path(path, module):
    """`_resolve` for a path an item names; in a module under app a first segment `db` is app's db."""
    return DB + path[1:] if module[:1] == ["app"] and path[:1] == ["db"] else _resolve(path, module)


def _db_paths(kind, text, module):
    """`app::db..` paths that a `use` tree, or the right side of a `type`, names from module."""
    if kind == "use":
        paths, least = archlint_rust.use_paths(text), 2
    else:
        paths, least = [re.split(r"\s*::\s*", p.replace("r#", "")) for p in PATH.findall(text.split("=", 1)[-1])], 3
    resolved = (_item_path(path, module) for path in paths)
    return ["::".join(path) for path in resolved if path and path[:2] == DB and len(path) >= least]


def _item_end(code, item):
    if item.group(3) == "type":
        return archlint_rust.top_level_end(code, item.end())
    end = code.find(";", item.end())
    return len(code) if end < 0 else end


def _re_exports(shown, rel, code):
    out = []
    for item in PATH_ITEM.finditer(code):
        module = _item_module(rel, code, item.start())
        if module is None or module[:2] == DB or not _outside_app(item, module):
            continue
        how = f"{_shown(item.group(1))} {item.group(3)}" if item.group(1) else item.group(3)
        paths = _db_paths(item.group(3), code[item.end():_item_end(code, item)], module)
        out += [f"S3 db-visibility: {shown} re-exports {path} with '{how}'" for path in paths]
    return out


def db_visibility(shown, rel, code):
    """S3 messages of one file under a feature crate's src/."""
    if in_db(rel):
        return []
    re_exporting = rel in RE_EXPORTING or rel.startswith("src/app/")
    return _mod_db(shown, rel, code) + (_re_exports(shown, rel, code) if re_exporting else [])


def _first_segments(code, keys):
    """Each of keys that code names as a path's first segment outside `use` statements, or after `extern crate`."""
    if not keys:
        return set()
    named = "|".join(sorted(map(re.escape, keys)))
    outside_use = USE.sub(lambda use: re.sub(r"[^\n]", " ", use.group()), code)
    direct = re.finditer(rf"(?<![\w:.])(?:::\s*)?({named})\s*::|\bextern\s+crate\s+({named})\b", outside_use)
    return {match.group(1) or match.group(2) for match in direct}


def sql_outside_db(shown, rel, code, names):
    """S4 messages of one file: `sqlx` in any segment, and each key of names that renames it as a first one."""
    if not rel.startswith("src/") or in_db(rel):
        return []
    trees = [path for use in USE.finditer(code) for path in archlint_rust.use_paths(use.group(1))]
    keys = set(names) - {"sqlx"}
    found = {"sqlx"} if SQLX.search(code) or any("sqlx" in path for path in trees) else set()
    found |= _first_segments(code, keys) | ({path[1 if path[0] == "" and len(path) > 1 else 0] for path in trees} & keys)
    return [f"S4 sql-outside-db: {shown} names sqlx" + ("" if name == "sqlx" else f" as '{name}'")
            for name in sorted(found)]

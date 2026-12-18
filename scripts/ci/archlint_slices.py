"""`archlint.py slices <root>`: rules for a rust-axum-slices workspace.

The workspace root's Cargo.toml names each crate's role; paths are relative to
that Cargo.toml, and a member in no list is a shared crate (`web`, `store`):

  [workspace.metadata.domainforge]
  structure = "slices"                 # required; the only value
  domain = ["crates/domain"]           # required, one or more
  features = ["crates/calculation"]    # required, one or more
  composition = ["crates/server"]      # required; the crates that may list features
  domain_allow = []                    # optional: framework crates the domain may use

Every Cargo.toml under <root> with that table is checked (`target/` skipped):

  S0 config              no table under <root>; a root or member Cargo.toml that
                         is not valid TOML; an unknown or missing key, a wrong
                         type, `structure` other than "slices"; a listed path
                         without a Cargo.toml, or one listed under two roles
  S1 feature-dependency  a member outside `composition` lists another feature
                         crate in [dependencies], [dev-dependencies],
                         [build-dependencies], or [target.*]
  S2 domain-dependency   a domain crate lists, in the same tables, a workspace
                         crate outside `domain` or a crate of FRAMEWORKS that
                         `domain_allow` does not name
  S3 db-visibility       in a feature crate: `mod db` in the app root
                         (src/app.rs, src/app/mod.rs) with `pub` or `pub(..)`;
                         `mod db` declared outside src/app/; or a `pub`/`pub(..)`
                         `use` or `type` whose path resolves to the local
                         `app::db` (`db::X`, `self::db`, `super::db::X`,
                         `crate::app::db`, braced trees, `as`), in src/lib.rs,
                         the app root, or a file under src/app/ outside db.
                         A path through another crate (`store::db::Db`) is not
                         one. A feature without db passes
  S4 sql-outside-db      a file under a feature's src/, outside src/app/db.rs
                         and src/app/db/, names `sqlx` or a key that renames it
                         (`package = "sqlx"`): a path, a `use` tree, or
                         `extern crate`. Only src/ is read, as boundaries.rs
                         in the reference reads it

Members, and the package each dependency names (by `path`, `package`, or
key), are read by archlint_cargo.py; a listed crate is always a member.
A message's first token after the code is the path the domain review reads.
Crate names compare with `-` and `_` as one character. Rust test code is
skipped as archlint_rust skips it. `tomllib` (Python 3.11+) is imported
inside the functions that read TOML, so `layered` and `cqrs` still run on older
Python. Pure stdlib.
"""
import os
import posixpath
import re

import archlint_cargo
import archlint_rust
from archlint_cargo import dig as _dig, name as _name, parse as _parse, read as _read, rel as _rel

NEEDS_TOMLLIB = "archlint: slices needs Python 3.11+"
TABLE = "[workspace.metadata.domainforge]"
ROLES = ("domain", "features", "composition")
REQUIRED = ("structure",) + ROLES
LISTS = ROLES + ("domain_allow",)
SKIP_DIRS = {"target", ".git"}
FRAMEWORKS = frozenset(name.replace("_", "-") for name in (
    "axum", "axum-extra", "tower", "tower-http", "hyper", "tokio", "sqlx", "sea-orm", "diesel", "serde",
    "serde_json", "utoipa", "async-trait", "reqwest", "tracing", "tracing-subscriber"))
APP_ROOTS = ("src/app.rs", "src/app/mod.rs")
VISIBILITY = r"(?<![\w])(pub\b(?:\s*\([^)]*\))?)\s*"
PUB_MOD_DB = re.compile(VISIBILITY + r"mod\s+(?:r#)?db\s*[;{]")
PUB_ITEM = re.compile(VISIBILITY + r"(use|type)\b([^;]*);")
MOD_DB = re.compile(r"(?<![\w])mod\s+(?:r#)?db\s*[;{]")
USE = re.compile(r"\buse\b([^;]*);")
PATH = re.compile(r"(?:::\s*)?(?:r#)?[A-Za-z_]\w*(?:\s*::\s*(?:r#)?[A-Za-z_]\w*)*")
METADATA_HEADER = re.compile(r"\[\s*workspace\s*\.\s*metadata\s*\]\s*(?:#.*)?$")


def available():
    return archlint_cargo.tomllib() is not None


def problems(table):
    """S0 reasons from the table's keys and types; listed paths are checked by check()."""
    if not isinstance(table, dict):
        return [f"{TABLE} must be a table"]
    reasons = [f"unknown key '{key}'" for key in table if key not in LISTS + ("structure",)]
    reasons += [f"missing key '{key}'" for key in REQUIRED if key not in table]
    if table.get("structure", "slices") != "slices":
        reasons.append("'structure' must be \"slices\"")
    for key in LISTS:
        value = table.get(key, [])
        if not (isinstance(value, list) and all(isinstance(item, str) for item in value)):
            reasons.append(f"'{key}' must be a list of strings")
        elif key in ("domain", "features") and key in table and not value:
            reasons.append(f"'{key}' must list at least one crate")
    return reasons


def _names_table(text):
    """True when unparsable text spells the table: its header, or `domainforge =` under [workspace.metadata]."""
    if "workspace.metadata.domainforge" in text:
        return True
    under = False
    for line in (line.strip() for line in text.splitlines()):
        under = bool(METADATA_HEADER.match(line)) if line.startswith("[") else under
        if under and re.match(r"domainforge\s*=", line):
            return True
    return False


def declares(text):
    """True when a Cargo.toml text holds the table, or names it but does not parse; False without tomllib."""
    if not available() or "domainforge" not in text:
        return False
    data, error = _parse(text)
    if error:
        return _names_table(text)
    return _dig(data, "workspace", "metadata", "domainforge") is not None


def config(text):
    """{list key: [str]} of a valid slices table; None when absent, invalid, or tomllib is missing."""
    if not declares(text):
        return None
    data, error = _parse(text)
    table = None if error else _dig(data, "workspace", "metadata", "domainforge")
    if table is None or problems(table):
        return None
    return {key: list(table.get(key, [])) for key in LISTS}


def _manifests(root):
    """(path, text) of each Cargo.toml under root that declares the table."""
    for folder, dirs, files in os.walk(root):
        dirs[:] = sorted(d for d in dirs if d not in SKIP_DIRS)
        path = os.path.join(folder, "Cargo.toml")
        if "Cargo.toml" in files and declares(_read(path)):
            yield path, _read(path)


def workspace_dirs(root):
    """Folders of the slices workspaces under root; empty without tomllib."""
    return [os.path.normpath(os.path.dirname(path)) for path, _ in _manifests(root)]


class _Slices(archlint_cargo.Workspace):
    def __init__(self, root, folder, data, table):
        self.roles = {key: [os.path.normpath(os.path.join(folder, p)) for p in table[key]] for key in ROLES}
        self.allow = {_name(crate) for crate in table.get("domain_allow", [])}
        super().__init__(root, folder, data, {p for key in ROLES for p in self.roles[key]})


def _listed(workspace, crate, forbidden):
    """Names of crate's dependencies whose package is in forbidden (normalized name -> shown name or None)."""
    for key, package in workspace.dependencies(crate):
        if _name(package) in forbidden:
            yield forbidden[_name(package)] or (key if _name(key) == _name(package) else package)


def _dependency_violations(ws):
    features = {_name(ws.names[p]): ws.names[p] for p in ws.roles["features"]}
    outside = {_name(ws.names[p]): ws.names[p] for p in ws.crates if p not in ws.roles["domain"]}
    forbidden = {**{name: None for name in FRAMEWORKS - ws.allow}, **outside}
    out = [f"S1 feature-dependency: {ws.manifest(crate)} lists feature crate '{name}'"
           for crate in ws.crates if crate not in ws.roles["composition"]
           for name in _listed(ws, crate, features) if _name(name) != _name(ws.names[crate])]
    return out + [f"S2 domain-dependency: {ws.manifest(crate)} lists '{name}'"
                  for crate in ws.roles["domain"] for name in _listed(ws, crate, forbidden)]


def _module(rel):
    """Module path of a file under src/: lib.rs is the crate root, app.rs and app/mod.rs are `app`."""
    parts = rel[len("src/"):-len(".rs")].split("/")
    return [] if parts == ["lib"] else parts[:-1] if parts[-1] == "mod" else parts


def _resolve(segments, module):
    """The crate-absolute path a path names from module; None for `::name`, another crate's root."""
    if segments[0] == "":
        return None
    scope = [] if segments[0] == "crate" else list(module)
    rest = segments[1:] if segments[0] in ("crate", "self") else segments
    while rest and rest[0] == "super" and scope:
        scope, rest = scope[:-1], rest[1:]
    return scope + rest


def _item_paths(kind, text):
    if kind == "use":
        return archlint_rust.use_paths(text)
    return [re.split(r"\s*::\s*", path.replace("r#", "")) for path in PATH.findall(text.split("=", 1)[-1])]


def _exports_db(shown, rel, code):
    """S3 per `pub`/`pub(..)` `use` or `type` whose path resolves to app::db."""
    out = []
    for item in PUB_ITEM.finditer(code):
        resolved = (_resolve(path, _module(rel)) for path in _item_paths(item.group(2), item.group(3)))
        if any(path and path[:2] == ["app", "db"] for path in resolved):
            out.append(f"S3 db-visibility: {shown} re-exports db with '{' '.join(item.group(1).split())} {item.group(2)}'")
    return out


def _in_db(rel):
    return rel == "src/app/db.rs" or rel.startswith("src/app/db/")


def _db_visibility(shown, rel, code):
    out = []
    if rel in APP_ROOTS:
        out += [f"S3 db-visibility: {shown} declares mod db with '{' '.join(m.group(1).split())}'"
                for m in PUB_MOD_DB.finditer(code)]
    elif not rel.startswith("src/app/") and MOD_DB.search(code):
        out.append(f"S3 db-visibility: {shown} declares mod db outside app")
    if rel in ("src/lib.rs", "src/app.rs") or (rel.startswith("src/app/") and not _in_db(rel)):
        out += _exports_db(shown, rel, code)
    return out


def _sqlx_names(ws, crate):
    """`sqlx` and each dependency key of crate that renames it, in code form."""
    return {"sqlx"} | {key.replace("-", "_") for key, package in ws.dependencies(crate) if _name(package) == "sqlx"}


def _sql_outside_db(shown, rel, code, names):
    if not rel.startswith("src/") or _in_db(rel):
        return []
    named = "|".join(sorted(map(re.escape, names)))
    direct = re.search(rf"(?<![\w])(?:{named})\s*::|\bextern\s+crate\s+(?:{named})\b", code)
    trees = (path for use in USE.finditer(code) for path in archlint_rust.use_paths(use.group(1)))
    used = any(path[1 if path[0] == "" and len(path) > 1 else 0] in names for path in trees)
    return [f"S4 sql-outside-db: {shown} names sqlx"] if direct or used else []


def _source_violations(ws):
    out = []
    for crate in ws.roles["features"]:
        names = _sqlx_names(ws, crate)
        for path in archlint_rust.rust_files(crate):
            shown, rel = _rel(path, ws.root), _rel(path, crate)
            code = archlint_rust.code_only(_read(path))
            out += _db_visibility(shown, rel, code) + _sql_outside_db(shown, rel, code, names)
    return out


def _path_problems(folder, table):
    """S0 reasons for a listed path without a Cargo.toml, or under two roles (`./` and a final `/` ignored)."""
    reasons = [f"lists '{p}' under '{key}', which has no Cargo.toml" for key in ROLES for p in table[key]
               if not os.path.isfile(os.path.join(folder, p, "Cargo.toml"))]
    seen = {}
    for key in ROLES:
        for path in dict.fromkeys(posixpath.normpath(p) for p in table[key]):
            if seen.setdefault(path, key) != key:
                reasons.append(f"'{path}' is listed under both '{seen[path]}' and '{key}'")
    return reasons


def _check_workspace(root, manifest, text):
    data, error = _parse(text)
    table = None if error else _dig(data, "workspace", "metadata", "domainforge")
    reasons = [error] if error else problems(table)
    folder = os.path.dirname(manifest)
    reasons = reasons or _path_problems(folder, table)
    if reasons:
        return [f"S0 config: {_rel(manifest, root)} {reason}" for reason in reasons]
    ws = _Slices(root, folder, data, table)
    broken = [f"S0 config: {ws.manifest(crate)} {reason}" for crate, reason in sorted(ws.broken.items())]
    return broken + _dependency_violations(ws) + _source_violations(ws)


def check(root):
    """S0-S4 messages for every slices workspace under root; raises without tomllib (main() exits 2 first)."""
    if not available():
        raise RuntimeError(NEEDS_TOMLLIB)
    found = list(_manifests(root))
    if not found:
        return [f"S0 config: Cargo.toml has no {TABLE} table; searched every Cargo.toml under the root"]
    messages = [message for path, text in found for message in _check_workspace(root, path, text)]
    return list(dict.fromkeys(messages))

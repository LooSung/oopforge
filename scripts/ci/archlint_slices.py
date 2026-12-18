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
                         [build-dependencies], or [target.*]: by a `path`, or
                         `workspace = true` whose entry has one, that names
                         the member. A registry crate of the same name is not
  S2 domain-dependency   a domain crate lists, in the same tables, a workspace
                         crate outside `domain` or a crate of FRAMEWORKS that
                         `domain_allow` does not name
  S3 db-visibility       in a feature crate: `mod db` outside the app module;
                         or, with a visibility that reaches outside `app`, a
                         `mod db` under app, or a `use`/`type` in src/lib.rs
                         or app that names a path to `app::db`
  S4 sql-outside-db      a file under a feature's src/, outside the db module,
                         names `sqlx` or a key that renames it
                         (`package = "sqlx"`)

S3 and S4 read the sources in archlint_slices_source.py, whose docstring gives
each exact reading and message.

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
import archlint_slices_source as source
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


def _listed(dependencies, forbidden):
    """Names of (key, package) dependencies whose package is in forbidden (normalized name -> shown name or None)."""
    for key, package in dependencies:
        if _name(package) in forbidden:
            yield forbidden[_name(package)] or (key if _name(key) == _name(package) else package)


def _dependency_violations(ws):
    features = {_name(ws.names[p]): ws.names[p] for p in ws.roles["features"]}
    outside = {_name(ws.names[p]): ws.names[p] for p in ws.crates if p not in ws.roles["domain"]}
    forbidden = {**{name: None for name in FRAMEWORKS - ws.allow}, **outside}
    out = [f"S1 feature-dependency: {ws.manifest(crate)} lists feature crate '{name}'"
           for crate in ws.crates if crate not in ws.roles["composition"]
           for name in _listed(ws.member_dependencies(crate), features) if _name(name) != _name(ws.names[crate])]
    return out + [f"S2 domain-dependency: {ws.manifest(crate)} lists '{name}'"
                  for crate in ws.roles["domain"] for name in _listed(ws.dependencies(crate), forbidden)]


def _sqlx_names(ws, crate):
    """`sqlx` and each dependency key of crate that renames it, in code form."""
    return {"sqlx"} | {key.replace("-", "_") for key, package in ws.dependencies(crate) if _name(package) == "sqlx"}


def _source_violations(ws):
    out = []
    for crate in ws.roles["features"]:
        names = _sqlx_names(ws, crate)
        for path in archlint_rust.rust_files(crate):
            shown, rel = _rel(path, ws.root), _rel(path, crate)
            code = archlint_rust.code_only(_read(path))
            out += source.db_visibility(shown, rel, code) + source.sql_outside_db(shown, rel, code, names)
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

#!/usr/bin/env python3
"""Self-test for the domain review in a rust-axum-slices workspace.

Covers rust_workspace.py, the slices readings in detectors.py and lang_rust.py,
the archlint adapter's slices mode, and main.py's Cargo.toml collection. Uses
in-memory manifests and temp dirs; runs no git command.
"""
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from review import main as review_main, rust_workspace  # noqa: E402
from review.archlint_adapter import _lint_root, parse_messages, select_modes  # noqa: E402
from review.detectors import scan  # noqa: E402
from review.model import (  # noqa: E402
    ARCHLINT_DB_VISIBILITY,
    ARCHLINT_DOMAIN_DEPENDENCY,
    ARCHLINT_FEATURE_DEPENDENCY,
    ARCHLINT_SLICES_CONFIG,
    ARCHLINT_SQL_OUTSIDE_DB,
    Changeset,
    DOMAIN_FRAMEWORK_IMPORT,
    LineRange,
    PUBLIC_MUTABLE_DOMAIN_FIELD,
    ReviewRun,
    RuleCatalog,
)
import archlint_slices  # noqa: E402

FAILURES = []
CATALOG = RuleCatalog.defaults()
TABLE = ('[workspace]\nmembers = ["crates/*"]\n\n[workspace.metadata.domainforge]\nstructure = "slices"\n'
         'domain = ["crates/core", "crates/contracts"]\nfeatures = ["crates/orders"]\ncomposition = ["crates/server"]\n'
         'domain_allow = ["serde", "async-trait"]\n')
HEAD = {"apps/api/Cargo.toml": TABLE, "apps/api/crates/core/Cargo.toml": '[package]\nname = "core"\n'}
BASE = {"apps/api/Cargo.toml": '[workspace]\nmembers = ["crates/*"]\n'}
CORE_PATH = "apps/api/crates/core/src/order.rs"
CORE = (
    "use serde::Serialize;\nuse async_trait::async_trait;\nuse serde_json::Value;\nuse tokio::sync::Mutex;\n\n"
    "pub struct Plain { pub a: i32, pub b: i32 }\n"
    "pub struct Mixed { pub a: i32, b: i32 }\n"
    "pub struct Restricted { pub a: i32, pub(crate) b: i32 }\n"
    "pub struct Tuple(pub u8, u8);\npub struct Marker;\npub struct Wide(pub (i64, i64));\n"
    "pub struct Checked { pub v: i32 }\nimpl Checked {\n    pub fn new(v: i32) -> Result<Self, Error> {\n"
    "        Ok(Self { v })\n    }\n}\n"
    "pub struct Alias { pub v: i32 }\nimpl Alias {\n    pub fn parse(v: i32) -> crate::Result<Self> {\n"
    "        Ok(Self { v })\n    }\n}\n"
    "pub struct Maybe<T> { pub v: T }\nimpl<T: Copy> Maybe<T> {\n    fn of(v: T) -> Option<Maybe<T>> {\n"
    "        Some(Maybe { v })\n    }\n}\n"
    "pub struct Parsed { pub v: i32 }\nimpl std::str::FromStr for Parsed {\n    type Err = Error;\n"
    "    fn from_str(s: &str) -> Result<Self, Self::Err> {\n        Ok(Parsed { v: 1 })\n    }\n}\n"
    "pub struct Infallible { pub v: i32 }\nimpl Infallible {\n    pub fn new(v: i32) -> Self {\n        Self { v }\n"
    "    }\n    pub fn item(&self) -> Option<Self::Item> {\n        None\n    }\n}\n"
    "mod inner {\n    pub struct Hidden { pub a: u8, b: u8 }\n}\n"
)
GUARDED = {"Mixed.a", "Restricted.a", "Tuple.0", "Checked.v", "Alias.v", "Maybe.v", "Parsed.v", "inner::Hidden.a"}
WIRE = "use axum::Json;\nuse serde::Deserialize;\npub struct Wire { pub a: u8, b: u8 }\n"
FILES = {
    CORE_PATH: CORE,
    "apps/api/crates/core/src/domain/nested.rs": "pub struct N { pub(crate) a: u8, pub b: u8 }\n",
    "apps/api/crates/orders/src/http/domain/wire.rs": WIRE,
    "apps/api/crates/legacy/domain/src/wire.rs": WIRE,
    "apps/api/web/src/domain/order.ts": "import { Injectable } from '@nestjs/common';\n",
    "services/billing/src/domain/plain.rs": "use serde::Serialize;\npub struct Plain { pub a: i32 }\n",
}


def check(name, ok):
    print(f"  [{'PASS' if ok else 'FAIL'}] {name}")
    if not ok:
        FAILURES.append(name)


def found(manifests, files=None):
    return {(v.rule_id, v.subject_key.split("::", 1)[1].split(":", 1)[-1], v.location.path)
            for v in scan(files or FILES, CATALOG, manifests)}


def by(rule, path, result):
    return {name for rule_id, name, where in result if rule_id == rule and where == path}


def test_domain_from_config():
    head = found(HEAD)
    check("rs domain crate listed in the table is a domain file without a /domain/ folder",
          by(DOMAIN_FRAMEWORK_IMPORT, CORE_PATH, head) == {"serde_json", "tokio"})
    check("rs domain_allow drops serde and async-trait (code form async_trait), serde_json stays",
          not by(DOMAIN_FRAMEWORK_IMPORT, CORE_PATH, head) & {"serde", "async_trait"})
    for path in ("apps/api/crates/orders/src/http/domain/wire.rs", "apps/api/crates/legacy/domain/src/wire.rs"):
        check(f"rs /domain/ folder outside the listed crates is not domain: {path.split('/')[3]}",
              not any(where == path for _, _, where in head))


def test_guarded_structs():
    fields = by(PUBLIC_MUTABLE_DOMAIN_FIELD, CORE_PATH, found(HEAD))
    check("rs slices domain reports pub fields of guarded structs only "
          "(private or pub(crate) field, Result<Self, _>, Result<Self>, Option<Name<T>>, impl FromStr)", fields == GUARDED)
    check("rs plain record, tuple-typed pub field, infallible new, and Option<Self::Item> are not guarded",
          not fields & {"Plain.a", "Plain.b", "Wide.0", "Infallible.v", "Restricted.b"})
    check("rs src/domain/ inside a domain crate keeps pub(crate) inside the domain",
          by(PUBLIC_MUTABLE_DOMAIN_FIELD, "apps/api/crates/core/src/domain/nested.rs", found(HEAD)) == {"N.b"})


def test_default_reading_kept():
    check("no manifests, or manifests without the table, read exactly as before",
          scan(FILES, CATALOG) == scan(FILES, CATALOG, {}) == scan(FILES, CATALOG, BASE))
    outside = {path: FILES[path] for path in ("apps/api/web/src/domain/order.ts", "services/billing/src/domain/plain.rs")}
    check("TypeScript inside the workspace and Rust outside it keep the default reading",
          scan(outside, CATALOG, HEAD) == scan(outside, CATALOG) and len(scan(outside, CATALOG)) == 3)
    invalid = {"apps/api/Cargo.toml": TABLE + "layers = []\n"}
    check("a table archlint reports as S0 is not read", scan(FILES, CATALOG, invalid) == scan(FILES, CATALOG))


def test_table_added_in_head():
    wire = "apps/api/crates/orders/src/http/domain/wire.rs"
    files = {CORE_PATH: CORE, wire: WIRE}
    run = ReviewRun.open("base", "head", Changeset({CORE_PATH: [LineRange(1, 60)], wire: [LineRange(1, 3)]}))
    run.assess(scan(files, CATALOG, HEAD), scan(files, CATALOG, BASE))
    paths = {(f.location.path, f.rule_id) for f in run.findings()}
    check("base without the table, head with it: the listed crate's findings are new",
          paths == {(CORE_PATH, DOMAIN_FRAMEWORK_IMPORT), (CORE_PATH, PUBLIC_MUTABLE_DOMAIN_FIELD)})
    check("base without the table: the unlisted /domain/ folder was read by the default rule",
          by(PUBLIC_MUTABLE_DOMAIN_FIELD, wire, found(BASE, files)) == {"Wire.a"})


def test_manifest_collection():
    check("manifest_paths: every ancestor Cargo.toml of a .rs file, nearest first, once; other files ignored",
          rust_workspace.manifest_paths([CORE_PATH, "apps/api/crates/core/src/lib.rs", "README.md"]) == [
              "apps/api/crates/core/src/Cargo.toml", "apps/api/crates/core/Cargo.toml", "apps/api/crates/Cargo.toml",
              "apps/api/Cargo.toml", "apps/Cargo.toml", "Cargo.toml"])
    check("collect keeps only the files the reader finds", rust_workspace.collect([CORE_PATH], HEAD.get) == HEAD)
    refs = {"base": {CORE_PATH: CORE, **BASE}, "head": {CORE_PATH: CORE, **HEAD}}
    saved = review_main._diff, review_main._read_at, review_main.scan_tree
    review_main._diff = lambda base, head, root: f"+++ b/{CORE_PATH}\n@@ -0,0 +1,60 @@\n"
    review_main._read_at = lambda ref, path, root: refs[ref].get(path)
    review_main.scan_tree = lambda root, ref, catalog: []
    try:
        report = review_main.review_pull_request("base", "head", "unused-root")
    finally:
        review_main._diff, review_main._read_at, review_main.scan_tree = saved
    check("main.review_pull_request reads Cargo.toml at each ref and passes it to scan",
          {f.rule_id for f in report.findings} == {DOMAIN_FRAMEWORK_IMPORT, PUBLIC_MUTABLE_DOMAIN_FIELD})


def write_tree(base, files):
    for rel, text in files.items():
        os.makedirs(os.path.dirname(os.path.join(base, rel)), exist_ok=True)
        with open(os.path.join(base, rel), "w") as fh:
            fh.write(text)


PLANTED = {
    "a/Cargo.toml": ('[workspace]\nmembers = ["crates/*"]\n\n[workspace.metadata.domainforge]\nstructure = "slices"\n'
                     'domain = ["crates/domain"]\nfeatures = ["crates/f", "crates/g"]\ncomposition = []\n'),
    "a/crates/domain/Cargo.toml": '[package]\nname = "domain"\n[dependencies]\ntokio = "1"\n',
    "a/crates/f/Cargo.toml": '[package]\nname = "f"\n[dependencies]\ng = { path = "../g" }\n',
    "a/crates/g/Cargo.toml": '[package]\nname = "g"\n',
    "a/crates/f/src/app.rs": "pub mod db;\n",
    "a/crates/f/src/http.rs": "use sqlx::Row;\n",
    "b/Cargo.toml": ('[workspace.metadata.domainforge]\nstructure = "slices"\ndomain = ["d"]\nfeatures = ["f"]\n'
                     'composition = []\nlayers = []\n'),
}
MESSAGES = {
    "S0 config: b/Cargo.toml unknown key 'layers'": (ARCHLINT_SLICES_CONFIG, "b/Cargo.toml"),
    "S1 feature-dependency: a/crates/f/Cargo.toml lists feature crate 'g'":
        (ARCHLINT_FEATURE_DEPENDENCY, "a/crates/f/Cargo.toml"),
    "S2 domain-dependency: a/crates/domain/Cargo.toml lists 'tokio'":
        (ARCHLINT_DOMAIN_DEPENDENCY, "a/crates/domain/Cargo.toml"),
    "S3 db-visibility: a/crates/f/src/app.rs declares mod app::db with 'pub'": (ARCHLINT_DB_VISIBILITY, "a/crates/f/src/app.rs"),
    "S4 sql-outside-db: a/crates/f/src/http.rs names sqlx": (ARCHLINT_SQL_OUTSIDE_DB, "a/crates/f/src/http.rs"),
}


def test_archlint_adapter():
    with tempfile.TemporaryDirectory() as tmp:
        write_tree(tmp, {"services/x/src/controller/a.rs": "\n", "examples/e/Cargo.toml": PLANTED["a/Cargo.toml"]})
        check("select_modes: no table outside excluded folders, no slices", select_modes(tmp, CATALOG) == ["layered"])
        write_tree(tmp, PLANTED)
        check("select_modes adds slices for a Cargo.toml with the table", select_modes(tmp, CATALOG) == ["layered", "slices"])
        messages = _lint_root(tmp, CATALOG)
        kept = {(v.rule_id, v.location.path) for v in parse_messages(messages, CATALOG)}
        check("archlint slices runs from the adapter; the review keeps the planted findings, not examples/",
              set(MESSAGES) <= set(messages) and kept == set(MESSAGES.values()))
    parsed = parse_messages(list(MESSAGES), CATALOG)
    check("S0-S4 messages map to the five rule IDs with the message's path, file-scoped",
          {(v.rule_id, v.location.path) for v in parsed} == set(MESSAGES.values())
          and all(v.scope == "file" for v in parsed))


SAME_LINE = ("#[derive(serde::Serialize, utoipa::ToSchema, serde::Deserialize)]\npub struct Foo;\n"
             "use serde::Serialize; use tokio::runtime::Runtime;\nuse async_trait::async_trait; extern crate axum;\n")
FACTORIES = (
    "pub struct Amount { pub value: f64 }\nimpl TryFrom<f64> for Amount {\n    type Error = E;\n"
    "    fn try_from(v: f64) -> Result<Self, E> { Ok(Amount { value: v }) }\n}\n"
    "pub struct Code { pub v: u8 }\nimpl core::str::FromStr for Code {\n    type Err = E;\n"
    "    fn from_str(s: &str) -> Result<Self, E> { Ok(Code { v: 1 }) }\n}\n"
    "pub struct Filter<F> { pub f: F }\nimpl<F> Filter<F>\nwhere\n    F: for<'a> Fn(&'a str) -> bool,\n{\n"
    "    pub fn new(f: F) -> Result<Self, E> { Ok(Self { f }) }\n}\n"
    "mod a {\n    pub struct Item { pub id: u32 }\n    impl Item {\n"
    "        pub fn new() -> Result<Self, ()> { Ok(Item { id: 1 }) }\n    }\n}\n"
    "mod b {\n    pub struct Item { pub id: u32 }\n}\n"
    "pub struct Angle { pub radians: f64 }\nmod float {\n    use super::Angle;\n    impl Angle {\n"
    "        pub fn new(r: f64) -> Option<Self> { Some(Angle { radians: r }) }\n    }\n}\n"
    "mod c {\n    pub struct Slot { pub n: u8 }\n}\nmod d {\n    pub struct Slot { pub n: u8 }\n}\n"
    "impl c::Slot {\n    pub fn new() -> Result<Self, E> { Ok(c::Slot { n: 1 }) }\n}\n"
    "pub struct Rate { pub value: f64 }\nimpl Rate {\n    pub fn new(v: f64) -> DomainResult<Self> { Ok(Rate { value: v }) }\n}\n"
    "pub fn build(v: u8) -> Result<Later, E> { Ok(Later { v }) }\npub struct Later { pub v: u8 }\n"
    "pub struct Shown { pub v: u8 }\nimpl std::fmt::Display for Shown {\n"
    "    fn fmt(&self, f: &mut Formatter) -> Result<Self, E> { Ok(()) }\n}\n"
)


def test_imports_and_guards():
    lines = {(v.location.lines.start, v.subject_key.rsplit(":", 1)[-1])
             for v in scan({CORE_PATH: SAME_LINE}, CATALOG, HEAD) if v.rule_id == DOMAIN_FRAMEWORK_IMPORT}
    check("A1 rs every framework on a line, each once, domain_allow filtered per crate (serde, async_trait)",
          lines == {(1, "utoipa"), (3, "tokio"), (4, "axum")})
    layered = sorted((v.location.lines.start, v.subject_key.rsplit(":", 1)[-1])
                     for v in scan({"src/domain/x.rs": SAME_LINE}, CATALOG) if v.rule_id == DOMAIN_FRAMEWORK_IMPORT)
    check("A1 rs layered domain (no allow list) reports every crate on the line, a repeated one once",
          layered == [(1, "serde"), (1, "utoipa"), (3, "serde"), (3, "tokio"), (4, "async_trait"), (4, "axum")])
    fields = by(PUBLIC_MUTABLE_DOMAIN_FIELD, CORE_PATH, found(HEAD, {CORE_PATH: FACTORIES}))
    check("C3 A11 rs guarded by TryFrom, FromStr, an HRTB-bound inherent impl, a factory in its own or an inner mod, "
          "and `impl c::Slot`; not by a Result alias, a free fn, another trait, or another mod's factory",
          fields == {"Amount.value", "Code.v", "Filter.f", "a::Item.id", "Angle.radians", "c::Slot.n"})


def test_archlint_subjects():
    dependency = "S2 domain-dependency: crates/domain/Cargo.toml lists '{}'"
    base = parse_messages([dependency.format("serde")], CATALOG)
    head = parse_messages([dependency.format("serde"), dependency.format("tokio")], CATALOG)
    run = ReviewRun.open("base", "head", Changeset({"crates/domain/Cargo.toml": [LineRange(1, 10)]}))
    run.assess(head, base)
    check("A3 a second archlint violation in one file is new; the one in base stays silent",
          [f.message for f in run.findings()] == [dependency.format("tokio")])
    broken = "S0 config: crates/memory/Cargo.toml is not valid TOML (Expected '}}' (at line {}, column 1))"
    run = ReviewRun.open("base", "head", Changeset({"crates/memory/Cargo.toml": [LineRange(1, 10)]}))
    run.assess(parse_messages([broken.format(6)], CATALOG), parse_messages([broken.format(4)], CATALOG))
    check("A3 a manifest broken in base and head is not new when the decoder's position moves", run.findings() == [])


def test_without_tomllib():
    saved = sys.modules.get("tomllib")
    sys.modules["tomllib"] = None
    try:
        same = scan(FILES, CATALOG, HEAD) == scan(FILES, CATALOG)
        with tempfile.TemporaryDirectory() as tmp:
            write_tree(tmp, PLANTED)
            modes = select_modes(tmp, CATALOG)
    finally:
        sys.modules.pop("tomllib")
        if saved is not None:
            sys.modules["tomllib"] = saved
    check("Python < 3.11: the review skips slices (default reading, no slices mode)", same and modes == [])


def main():
    if not archlint_slices.available():
        print("slices domain-review self-test: SKIP (needs Python 3.11+ for tomllib)")
        return 0
    print("slices domain-review self-test:")
    for test in (test_domain_from_config, test_guarded_structs, test_default_reading_kept, test_table_added_in_head,
                 test_manifest_collection, test_archlint_adapter, test_imports_and_guards, test_archlint_subjects,
                 test_without_tomllib):
        test()
    print("RESULT:", "PASS" if not FAILURES else f"FAIL ({FAILURES})")
    return 1 if FAILURES else 0


if __name__ == "__main__":
    sys.exit(main())

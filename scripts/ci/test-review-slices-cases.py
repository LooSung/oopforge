#!/usr/bin/env python3
"""Planted cases for the domain review beyond test-review-slices.py: archlint subject keys, guarded-struct
factories, and braced `use` groups.

Each case names the re-review finding it covers (N# claude, agy# antigravity) and
failed on the code before its fix, except the ones named a guard. Uses temp
dirs and in-memory files; runs no git command.
"""
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from review.archlint_adapter import _lint_root, parse_messages  # noqa: E402
from review.detectors import scan  # noqa: E402
from review.model import (  # noqa: E402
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
WORKSPACE = {
    "Cargo.toml": ('[workspace]\nmembers = ["crates/*"]\n\n[workspace.metadata.domainforge]\nstructure = "slices"\n'
                   'domain = ["crates/domain"]\nfeatures = ["crates/f"]\ncomposition = []\n'),
    "crates/domain/Cargo.toml": '[package]\nname = "domain"\n',
    "crates/f/Cargo.toml": '[package]\nname = "f"\n[dependencies]\ndb_driver = { package = "sqlx", version = "0.9" }\n',
    "crates/f/src/lib.rs": "mod app;\npub mod http;\n",
    "crates/f/src/app.rs": "mod db;\npub mod leak;\n",
    "crates/f/src/app/db.rs": "pub fn leak_probe() {}\npub fn leak_two() {}\n",
    "crates/f/src/app/leak.rs": "pub use super::db::leak_probe;\n",
    "crates/f/src/http.rs": "use sqlx::Row;\n",
}
SECOND = {
    "crates/f/src/app/leak.rs": "pub use super::db::leak_probe;\npub use super::db::leak_two;\n",
    "crates/f/src/http.rs": "use sqlx::Row;\nuse db_driver::Pool;\n",
}
SLICES = {"Cargo.toml": WORKSPACE["Cargo.toml"].replace("composition = []", 'composition = []\ndomain_allow = ["serde"]')}
DOMAIN = "crates/domain/src/x.rs"


def check(name, ok):
    print(f"  [{'PASS' if ok else 'FAIL'}] {name}")
    if not ok:
        FAILURES.append(name)


def lint(tmp, name, files):
    root = os.path.join(tmp, name)
    for rel, text in files.items():
        os.makedirs(os.path.dirname(os.path.join(root, rel)), exist_ok=True)
        with open(os.path.join(root, rel), "w") as fh:
            fh.write(text)
    return [message.replace(root + "/", "") for message in _lint_root(root, CATALOG)]


def new_findings(base, head, path):
    run = ReviewRun.open("base", "head", Changeset({path: [LineRange(1, 10)]}))
    run.assess(parse_messages(head, CATALOG), parse_messages(base, CATALOG))
    return [finding.message for finding in run.findings()]


def test_second_item_in_a_flagged_file():
    with tempfile.TemporaryDirectory() as tmp:
        base, head = lint(tmp, "base", WORKSPACE), lint(tmp, "head", {**WORKSPACE, **SECOND})
    check("N4 a second db re-export in a file that already has one is new",
          new_findings(base, head, "crates/f/src/app/leak.rs")
          == ["S3 db-visibility: crates/f/src/app/leak.rs re-exports app::db::leak_two with 'pub use'"])
    check("N4 a second name of sqlx in a file that already names it is new",
          new_findings(base, head, "crates/f/src/http.rs")
          == ["S4 sql-outside-db: crates/f/src/http.rs names sqlx as 'db_driver'"])


def test_same_item_changed():
    flat = "L1 flat-package: app/calc mixes layers {} in one folder"
    three, two = "['controller', 'repository', 'service']", "['controller', 'service']"
    check("N8 a flat folder that mixes fewer layers is not new",
          new_findings([flat.format(three)], [flat.format(two)], "app/calc") == [])
    check("N8 guard: a flat folder that mixes one more layer is worsened, so new",
          new_findings([flat.format(two)], [flat.format(three)], "app/calc") == [flat.format(three)])
    c2 = "C2 command-returns-read: app/command_service.py::{} returns read-shaped '{}'"
    check("N8 a C2 method whose read-shaped return type changes is not new",
          new_findings([c2.format("create", "Foo")], [c2.format("create", "FooView")], "app/command_service.py") == [])
    check("N8 guard: a second C2 method in the same file is new",
          new_findings([c2.format("create", "Foo")], [c2.format("create", "Foo"), c2.format("update", "Foo")],
                       "app/command_service.py") == [c2.format("update", "Foo")])
    s3 = "S3 db-visibility: crates/f/src/app.rs re-exports app::db::Store with '{}'"
    check("N8 an S3 re-export narrowed from pub to pub(crate) is not new",
          new_findings([s3.format("pub use")], [s3.format("pub(crate) use")], "crates/f/src/app.rs") == [])


GUARDS = (
    "mod a {\n    pub struct PlainDto { pub x: i32 }\n}\nmod b {\n    impl crate::other_file::PlainDto {\n"
    "        pub fn new(x: i32) -> Result<Self, ()> { Ok(Self { x }) }\n    }\n}\n"
    "mod wire {\n    pub struct Request { pub a: i32 }\n}\nimpl TryFrom<i32> for other::Request {\n    type Error = ();\n"
    "    fn try_from(a: i32) -> Result<Self, ()> { Err(()) }\n}\n"
    "pub struct Angle { pub r: f64 }\nmod float {\n    use super::Angle;\n    impl Angle {\n"
    "        pub fn new(r: f64) -> Option<Self> { None }\n    }\n}\n"
)


CONTROLS = (
    "mod inner {\n    pub struct Item { pub a: i32 }\n}\nimpl crate::domain::x::inner::Item {\n"
    "    pub fn new(a: i32) -> Option<Self> { None }\n}\n"
    "mod a {\n    pub struct X { pub v: i32 }\n}\nmod b {\n    use super::a;\n    impl a::X {\n"
    "        pub fn new(v: i32) -> Result<Self, ()> { Err(()) }\n    }\n}\n"
)


def found(files, manifests, rule):
    return sorted((v.location.lines.start, v.subject_key.rsplit(":", 1)[-1])
                  for v in scan(files, CATALOG, manifests) if v.rule_id == rule)


def test_guards_and_braced_groups():
    check("agy5 an impl with a path to another module guards no struct here; an unqualified one still guards",
          found({DOMAIN: GUARDS}, SLICES, PUBLIC_MUTABLE_DOMAIN_FIELD) == [(16, "Angle.r")])
    check("agy5 guard: a path that ends in the struct's module still guards it",
          found({DOMAIN: CONTROLS}, SLICES, PUBLIC_MUTABLE_DOMAIN_FIELD) == [(2, "Item.a"), (8, "X.v")])
    braced = "use {serde, tokio};\nuse {utoipa as u};\nfn f() { use axum; }\nuse ::{\n    serde::Serialize,\n" \
             "    tokio::sync::{Mutex, mpsc},\n    std::{fmt, hyper},\n};\n"
    check("agy7 braced root use groups name each top-level crate on its line; domain_allow drops serde",
          found({DOMAIN: braced}, SLICES, DOMAIN_FRAMEWORK_IMPORT) == [(1, "tokio"), (2, "utoipa"), (3, "axum"), (6, "tokio")])


def test_default_reading():
    check("agy7 the default (layered) reading reads braced root groups too",
          found({"src/domain/x.rs": "use {serde, tokio};\n"}, {}, DOMAIN_FRAMEWORK_IMPORT) == [(1, "serde"), (1, "tokio")])


def main():
    print("slices domain-review cases:")
    tests = [test_same_item_changed, test_default_reading]
    if archlint_slices.available():
        tests += [test_second_item_in_a_flagged_file, test_guards_and_braced_groups]
    else:
        print("  SKIP the cases that read a slices workspace (needs Python 3.11+ for tomllib)")
    for test in tests:
        test()
    print("RESULT:", "PASS" if not FAILURES else f"FAIL ({FAILURES})")
    return 1 if FAILURES else 0


if __name__ == "__main__":
    sys.exit(main())

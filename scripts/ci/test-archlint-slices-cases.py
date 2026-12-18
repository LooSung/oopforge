#!/usr/bin/env python3
"""Planted cases for `archlint.py slices` beyond test-archlint-slices.py, whose CLEAN workspace they extend.

Each case names the review finding it covers (A# antigravity, C# claude) and
failed on the code before the fix. A crash counts as that case's failure.
"""
import importlib.util
import os
import re
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("slices_base", os.path.join(HERE, "test-archlint-slices.py"))
base = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(base)
archlint, package, CLEAN, ROOT, TABLE = base.archlint, base.package, base.CLEAN, base.ROOT, base.TABLE
INVALID = re.compile(r" is not valid TOML \(.*")


def lint(root):
    try:
        return sorted(INVALID.sub(" is not valid TOML (..)", m) for m in archlint.lint("slices", root))
    except Exception as error:  # a crash fails this case; the next cases still run
        return [f"crash: {type(error).__name__}: {error}"]


def expect(tmp, name, files, want):
    root = base.write_tree(os.path.join(tmp, re.sub(r"\W+", "-", name)), {**CLEAN, **files})
    got = lint(root)
    base.check(f"{name}: {len(got)} violations, expected {len(want)}", got == sorted(want))
    if got != sorted(want):
        print("    got:", got)


def calc(body):
    return package("calculation", '[dependencies]\ndomain = { workspace = true }\nweb = { path = "../web" }\n' + body)


S3_FILES = {
    "crates/calculation/src/app.rs": ("mod db;\nmod service;\nmod nested;\npub use service::CalculationService;\n"
                                      "pub use db;\npub(crate) use self::db as leaked;\npub type Store = db::Store;\n"),
    "crates/calculation/src/app/service.rs": "pub use super::db::Store;\npub struct CalculationService;\n",
    "crates/calculation/src/app/nested/deep.rs": "pub use super::super::db::{rows::read as r};\n",
    "crates/calculation/src/app/db/rows.rs": "pub use crate::app::db::Store;\n",
    "crates/calculation/src/lib.rs": "mod app;\npub mod http;\npub use crate::app::{db::Store, CalculationService};\n",
    "crates/memory/src/app.rs": "mod db;\nmod service;\npub use store::db::Db;\npub use ::db::Pool;\npub use service::db::X;\n",
}
S3_WANT = [f"S3 db-visibility: crates/{path} re-exports db with '{how}'" for path, how in (
    ("calculation/src/app.rs", "pub use"), ("calculation/src/app.rs", "pub(crate) use"),
    ("calculation/src/app.rs", "pub type"), ("calculation/src/app/service.rs", "pub use"),
    ("calculation/src/app/nested/deep.rs", "pub use"), ("calculation/src/lib.rs", "pub use"))]


def test_db_visibility(tmp):
    expect(tmp, "A2 C1 A9 S3: re-export of app::db from app files and lib.rs, not via another crate", S3_FILES, S3_WANT)


def test_renames(tmp):
    expect(tmp, "A4 S1/S2: only the real package counts, the key is an alias", {
        "Cargo.toml": ROOT + TABLE.replace("domain_allow = []", 'domain_allow = ["serde"]'),
        "crates/domain/Cargo.toml": package("domain", '[dependencies]\nserde_json = { package = "pure-helper", version = "1" }\n'
                                                      'tokio = { package = "serde", version = "1" }\n'
                                                      'rt = { package = "tokio", version = "1" }\n'),
        "crates/calculation/Cargo.toml": calc('memory = { package = "bumpalo", version = "3" }\n')},
        ["S2 domain-dependency: crates/domain/Cargo.toml lists 'tokio'"])
    expect(tmp, "C5 S1/S2: a path-only rename resolves to the crate, also through workspace = true", {
        "Cargo.toml": ROOT.replace("calc = {", 'memo = { path = "crates/memory" }\ncalc = {') + TABLE,
        "crates/memory/Cargo.toml": package("memory", '[dependencies]\ncalc2 = { path = "../calculation" }\n'),
        "crates/web/Cargo.toml": package("web", '[dependencies]\nmemo = { workspace = true }\n'),
        "crates/domain/Cargo.toml": package("domain", '[dependencies]\nshared = { path = "../web" }\n')}, [
        "S1 feature-dependency: crates/memory/Cargo.toml lists feature crate 'calculation'",
        "S1 feature-dependency: crates/web/Cargo.toml lists feature crate 'memory'",
        "S2 domain-dependency: crates/domain/Cargo.toml lists 'web'"])


def test_sql_outside_db(tmp):
    expect(tmp, "A8 C5 C12 S4: braced trees and a renamed sqlx in src/; build.rs, benches/, examples/ not read", {
        "crates/calculation/src/http.rs": "use {sqlx as s};\npub fn run() { let _ = s::query; }\n",
        "crates/calculation/src/app/service.rs": "use ::{sqlx};\npub struct CalculationService;\n",
        "crates/calculation/build.rs": "fn main() { let _ = sqlx::query; }\n",
        "crates/calculation/benches/load.rs": "use sqlx::Row;\n",
        "crates/calculation/examples/demo.rs": "use sqlx::Row;\n",
        "crates/memory/Cargo.toml": package("memory", '[dependencies]\ndb-driver = { package = "sqlx", version = "0.9" }\n'),
        "crates/memory/src/http.rs": "use db_driver::Row;\n",
        "crates/memory/src/app.rs": "use crate::db_driver_free::Thing;\npub struct MemoryService;\n"}, [
        "S4 sql-outside-db: crates/calculation/src/http.rs names sqlx",
        "S4 sql-outside-db: crates/calculation/src/app/service.rs names sqlx",
        "S4 sql-outside-db: crates/memory/src/http.rs names sqlx"])


def test_unreadable_manifests(tmp):
    expect(tmp, "A5 C7 S0: a member Cargo.toml that is not TOML is reported, not read as empty", {
        "crates/memory/Cargo.toml": package("memory", '[dependencies]\ncalculation = { path = "../calculation"\n')},
        ["S0 config: crates/memory/Cargo.toml is not valid TOML (..)"])
    expect(tmp, "C7 S0: a broken inline domainforge table under [workspace.metadata] is not valid TOML", {
        "Cargo.toml": ROOT + '[workspace.metadata]\ndomainforge = { structure = "slices", domain = ["crates/domain"]\n'},
        ["S0 config: Cargo.toml is not valid TOML (..)"])
    shapes = ROOT.replace('[workspace.dependencies]\n', 'exclude = "crates/web"\ndependencies = "oops"\n\n[unused]\n')
    expect(tmp, "A5 S0: odd shapes (target = 1, package.name = 3, dependencies and exclude strings) do not crash", {
        "Cargo.toml": shapes + TABLE.replace('"crates/memory"]', '"crates/memory", "crates/odd"]'),
        "crates/web/Cargo.toml": 'target = 1\n[package]\nname = "web"\n[dependencies]\ndomain = { path = 3 }\n',
        "crates/odd/Cargo.toml": '[package]\nname = 3\n[target.unix]\ndependencies = 1\n',
        "crates/store/Cargo.toml": '[package]\nname = "store"\n[target.x]\n[dependencies]\nsqlx = 1\n'}, [])


def test_roles(tmp):
    twice = TABLE.replace('composition = ["crates/server"]', 'composition = ["crates/server", "./crates/memory/"]')
    expect(tmp, "C4 S0: a crate under two roles, spelled with ./ and a final /", {
        "Cargo.toml": ROOT + twice.replace('domain = ["crates/domain"]', 'domain = ["crates/domain", "crates/calculation"]')}, [
        "S0 config: Cargo.toml 'crates/calculation' is listed under both 'domain' and 'features'",
        "S0 config: Cargo.toml 'crates/memory' is listed under both 'features' and 'composition'"])


def test_members(tmp):
    only_server = ROOT.replace('members = ["crates/*"]', 'members = ["crates/server"]\nexclude = ["crates/old"]')
    expect(tmp, "C11: path dependencies inside the folder are members, transitively; outside or excluded are not", {
        "Cargo.toml": only_server + TABLE,
        "crates/calculation/Cargo.toml": calc('outside = { path = "../../../c11-outside" }\nold = { path = "../old" }\n'),
        "../c11-outside/Cargo.toml": package("outside", '[dependencies]\nmemory = "1"\n'),
        "crates/web/Cargo.toml": package("web", '[dependencies]\nstore = { path = "../store" }\n'),
        "crates/store/Cargo.toml": package("store", '[dependencies]\nmemory = { path = "../memory" }\n'),
        "crates/old/Cargo.toml": package("old", '[dependencies]\nmemory = { path = "../memory" }\n'),
        "crates/domain/Cargo.toml": package("domain", '[dependencies]\nweb = { path = "../web" }\n')}, [
        "S1 feature-dependency: crates/store/Cargo.toml lists feature crate 'memory'",
        "S2 domain-dependency: crates/domain/Cargo.toml lists 'web'"])
    globbed = ROOT.replace('members = ["crates/*"]', 'members = ["crates/*", "crates/old/*"]\n'
                                                     'exclude = ["crates/legacy*", "crates/old"]')
    lists_memory = '[dependencies]\nmemory = { path = "../memory" }\n'
    expect(tmp, "A10: exclude by glob and by a folder above the crate", {
        "Cargo.toml": globbed + TABLE,
        "crates/legacy_tool/Cargo.toml": package("legacy_tool", lists_memory),
        "crates/old/inner/Cargo.toml": package("inner", lists_memory.replace("../memory", "../../memory"))}, [])


def main():
    if not base.archlint_slices.available():
        print("archlint slices cases: SKIP (needs Python 3.11+ for tomllib)")
        return 0
    print("archlint slices cases:")
    with tempfile.TemporaryDirectory() as tmp:
        for test in (test_db_visibility, test_renames, test_sql_outside_db, test_unreadable_manifests, test_roles,
                     test_members):
            test(tmp)
    print("RESULT:", "PASS" if not base.FAILURES else f"FAIL ({base.FAILURES})")
    return 1 if base.FAILURES else 0


if __name__ == "__main__":
    sys.exit(main())

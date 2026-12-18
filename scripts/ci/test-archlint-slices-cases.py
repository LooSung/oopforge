#!/usr/bin/env python3
"""Planted cases for `archlint.py slices` beyond test-archlint-slices.py, whose CLEAN workspace they extend.

Each case names the review finding it covers (A# antigravity, C# claude; N#,
agy#, M1 and m# from the re-reviews) and failed on the code before its fix,
except one named a guard. A crash counts as that case's failure.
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
TAG = "Signature: 8a477f597d28d172789f06886806bc55\n"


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
S3_WANT = [f"S3 db-visibility: crates/{path} re-exports {item} with '{how}'" for path, item, how in (
    ("calculation/src/app.rs", "app::db", "pub use"), ("calculation/src/app.rs", "app::db", "pub(crate) use"),
    ("calculation/src/app.rs", "app::db::Store", "pub type"), ("calculation/src/app/service.rs", "app::db::Store", "pub use"),
    ("calculation/src/app/nested/deep.rs", "app::db::rows::read", "pub use"),
    ("calculation/src/lib.rs", "app::db::Store", "pub use"))]


def test_db_visibility(tmp):
    expect(tmp, "A2 C1 A9 S3: re-export of app::db from app files and lib.rs, not via another crate", S3_FILES, S3_WANT)


APP = "mod db;\nmod service;\npub use service::CalculationService;\n"


def s3(path, item, how):
    return f"S3 db-visibility: crates/calculation/src/{path} {item} with '{how}'"


def test_db_visibility_by_module(tmp):
    expect(tmp, "N1: a re-export inside an inline mod of app.rs resolves from that mod", {
        "crates/calculation/src/app.rs": APP + "pub mod extra { pub use super::db::leak_probe; }\n"},
        [s3("app.rs", "re-exports app::db::leak_probe", "pub use")])
    expect(tmp, "N2: in app/service.rs pub(super), pub(in crate::app), pub(self) stay in app; pub(crate) leaves", {
        "crates/calculation/src/app/service.rs": "pub(super) use super::db::Store;\npub(in crate::app) use super::db::Pool;\n"
                                                 "pub(self) use super::db::Row;\npub(crate) use super::db::Leak;\n"},
        [s3("app/service.rs", "re-exports app::db::Leak", "pub(crate) use")])
    expect(tmp, "N7 agy1: a lifetime 'db or a fn-pointer parameter named db is not a path", {
        "crates/calculation/src/app.rs": APP + "pub type Text<'db> = std::borrow::Cow<'db, str>;\n"
                                               "pub type Tx<'db> = store::Tx<'db>;\n"
                                               "pub type Callback = fn(db: &store::Db) -> Result<(), String>;\n"}, [])
    expect(tmp, "agy4: a pub type is read to its ; outside brackets, fn-pointer signatures included", {
        "crates/calculation/src/app.rs": APP + "pub type A = ([u8; 4], db::Pool);\npub type F = fn([u8; 4]) -> db::Store;\n"},
        [s3("app.rs", "re-exports app::db::Pool", "pub type"), s3("app.rs", "re-exports app::db::Store", "pub type")])
    expect(tmp, "agy4: pub mod db below the app root counts when it reaches outside app", {
        "crates/calculation/src/app/sub.rs": "pub mod db;\npub mod other { pub(crate) mod db {} }\n"
                                             "mod inner { pub(super) mod db {} }\n"},
        [s3("app/sub.rs", "declares mod app::sub::db", "pub"),
         s3("app/sub.rs", "declares mod app::sub::other::db", "pub(crate)")])


def test_db_visibility_scope(tmp):
    expect(tmp, "S3 scope: a private use in lib.rs leaves app; pub(self) and pub(in crate::app) in the app root and "
                "items in a fn body do not", {
        "crates/calculation/src/lib.rs": "mod app;\npub mod http;\nuse crate::app::db::Store;\n",
        "crates/calculation/src/app.rs": APP + "pub(self) use db::Hidden;\npub(in crate::app) use db::Kept;\n"
                                               "pub fn f() {\n    pub use self::db::Inner;\n}\n"},
        [s3("lib.rs", "re-exports app::db::Store", "use")])
    expect(tmp, "S3 guard: any pub on mod db at the top of the app root counts (816901e), pub(in crate::app) too", {
        "crates/calculation/src/app.rs": "pub(in crate::app) mod db;\nmod service;\npub use service::CalculationService;\n"},
        [s3("app.rs", "declares mod app::db", "pub(in crate::app)")])


def test_db_through_imported_name(tmp):
    expect(tmp, "M1: below the app root a path whose first segment is db names app::db, as use super::db; makes it", {
        "crates/calculation/src/app/service.rs": "use super::db;\npub use db::Store;\npub struct CalculationService;\n",
        "crates/calculation/src/app/handle.rs": "use crate::app::db;\npub type Handle = db::Probe;\n",
        "crates/calculation/src/app.rs": APP + "pub mod extra {\n    use super::db;\n    pub use db::X;\n}\n"},
        [s3("app/service.rs", "re-exports app::db::Store", "pub use"), s3("app.rs", "re-exports app::db::X", "pub use"),
         s3("app/handle.rs", "re-exports app::db::Probe", "pub type")])
    expect(tmp, "M1 guard: other first segments read as before; accepted: a child mod db of app/x.rs counts as app::db", {
        "crates/calculation/src/app/service.rs": "use super::db as store;\npub use store::Probe;\npub use self::db::Own;\n"
                                                 "pub use store::db::Db;\nmod db {\n    pub struct Own;\n}\n"
                                                 "pub use db::Own as Mine;\npub struct CalculationService;\n"},
        [s3("app/service.rs", "re-exports app::db::Own", "pub use")])


PLANTED_DB = os.path.join(HERE, "..", "..", "examples", "calculator-rust-slices", "crates", "server", "tests", "slices",
                          "planted_db.rs")
PLANTED_FILES = {"SERVICE": "src/app/service.rs", "APP": "src/app.rs", "&[]": "src/lib.rs"}


def reference_lines(name):
    """(file, line) of the reference's `const <name>` table in planted_db.rs."""
    with open(PLANTED_DB) as fh:
        text = fh.read()
    table = text[text.index(f"const {name}"):]
    rows = re.finditer(r'\(\s*(SERVICE|APP|&\[\]),\s*"((?:[^"\\]|\\.)*)",?\s*\)', table[:table.index("];")])
    return [(PLANTED_FILES[row.group(1)], row.group(2).replace('\\"', '"')) for row in rows]


def flagged(tmp, index, rel, line):
    """True when archlint reports S3 for line written as the feature file rel of the CLEAN workspace."""
    path = f"crates/calculation/{rel}"
    root = base.write_tree(os.path.join(tmp, f"reference-{index}"), {**CLEAN, path: line + "\n"})
    return any(message.startswith(f"S3 db-visibility: {path} ") for message in lint(root))


def test_matches_reference_db_items(tmp):
    planted, kept = reference_lines("PLANTED"), reference_lines("KEPT")
    rows = [(rel, line, want) for want, table in ((True, planted), (False, kept)) for rel, line in table]
    wrong = [line for index, (rel, line, want) in enumerate(rows) if flagged(tmp, index, rel, line) != want]
    base.check(f"S3 reads what boundaries.rs db_items reads: its {len(planted)} planted lines reported, "
               f"its {len(kept)} kept lines not", rows and not wrong)
    if wrong:
        print("    differs on:", wrong)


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
        "S4 sql-outside-db: crates/memory/src/http.rs names sqlx as 'db_driver'"])


def test_sql_first_segment(tmp):
    renames = '[dependencies]\nrepo = { package = "sqlx", version = "0.9" }\n[dev-dependencies]\nhelper = { package = "sqlx" }\n'
    expect(tmp, "N3 agy3 m1: a key renaming sqlx counts only as a path's first segment; sqlx itself in any segment", {
        "crates/calculation/Cargo.toml": calc(renames.replace("[dependencies]\n", "")),
        "crates/calculation/src/http.rs": "pub fn f(x: X) {\n    crate::shared::repo::run();\n    x.repo::<u8>();\n"
                                          "    crate::foo::sqlx::helper();\n    other_crate::sqlx::Ext::run();\n"
                                          "    crate::helper::thing();\n}\n",
        "crates/calculation/src/app/service.rs": "pub fn g() { ::repo::query(); }\npub struct CalculationService;\n"},
        ["S4 sql-outside-db: crates/calculation/src/app/service.rs names sqlx as 'repo'",
         "S4 sql-outside-db: crates/calculation/src/http.rs names sqlx"])


def test_sql_any_segment(tmp):
    expect(tmp, "m1: sqlx in a later segment of a path or use tree; my_sqlx::, sqlx_helpers::, .sqlx::<T>() are not", {
        "crates/calculation/Cargo.toml": calc('repo = { package = "sqlx", version = "0.9" }\n'),
        "crates/calculation/src/http.rs": 'pub fn f() {\n    store::sqlx::query::<store::sqlx::Sqlite>("");\n}\n',
        "crates/calculation/src/app/service.rs": "use store::sqlx;\npub struct CalculationService;\n",
        "crates/calculation/src/app/rows.rs": "use store::{sqlx::query};\n",
        "crates/calculation/src/app/clean.rs": "pub fn g(x: X) {\n    store::repo::query();\n    my_sqlx::x();\n"
                                               "    sqlx_helpers::y();\n    x.sqlx::<u8>();\n}\n"},
        [f"S4 sql-outside-db: crates/calculation/src/{rel} names sqlx" for rel in ("http.rs", "app/service.rs", "app/rows.rs")])


def test_sql_key_in_braced_use(tmp):
    expect(tmp, "m3: a renamed key in a nested braced use is no first segment; at a braced root or after use<> it is", {
        "crates/calculation/Cargo.toml": calc('repo = { package = "sqlx", version = "0.9" }\n'),
        "crates/calculation/src/http.rs": "use crate::shared::{repo::run, other::{repo}};\n",
        "crates/calculation/src/app/service.rs": "use {repo::Row};\npub struct CalculationService;\n",
        "crates/calculation/src/app/rows.rs": "pub fn f(x: &u8) -> impl Sized + use<'_> {\n    repo::query();\n    x\n}\n"},
        [f"S4 sql-outside-db: crates/calculation/src/{path} names sqlx as 'repo'" for path in ("app/service.rs", "app/rows.rs")])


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


def test_member_resolution(tmp):
    expect(tmp, "N6: a registry crate named like a feature is not S1; a workspace entry with a path is", {
        "Cargo.toml": ROOT.replace("calc = {", 'memo = { path = "crates/memory" }\ncalc = {') + TABLE,
        "crates/web/Cargo.toml": package("web", '[dependencies]\nmemory = "1"\n'),
        "crates/store/Cargo.toml": package("store", '[dependencies]\nmemo = { workspace = true }\n')},
        ["S1 feature-dependency: crates/store/Cargo.toml lists feature crate 'memory'"])
    nested = ROOT.replace('members = ["crates/*"]', 'members = ["crates/**", "nested/**"]\nexclude = ["nested/**/ignored"]')
    lists_deep = '[dependencies]\nmemory = { path = "../../../crates/memory" }\n'
    expect(tmp, "agy6: ** in members and exclude spans folders; target/ is skipped", {
        "Cargo.toml": nested + TABLE,
        "nested/deep/bad/Cargo.toml": package("bad", lists_deep),
        "nested/deep/ignored/Cargo.toml": package("ignored", lists_deep),
        "crates/calculation/target/CACHEDIR.TAG": TAG,
        "crates/calculation/target/package/x/Cargo.toml": package("x", lists_deep.replace("../../../crates", "../../../.."))},
        ["S1 feature-dependency: nested/deep/bad/Cargo.toml lists feature crate 'memory'"])


def test_member_named_target(tmp):
    expect(tmp, "m5: a member folder named target is read; the root target/ and a target/ with CACHEDIR.TAG are not", {
        "Cargo.toml": ROOT.replace('members = ["crates/*"]', 'members = ["crates/*", "**/y"]') + TABLE,
        "crates/target/Cargo.toml": package("tgt", '[dependencies]\nmemory = { path = "../memory" }\n'),
        "target/package/y/Cargo.toml": package("y", '[dependencies]\nmemory = { path = "../../../crates/memory" }\n'),
        "crates/web/target/CACHEDIR.TAG": TAG,
        "crates/web/target/package/y/Cargo.toml": package("y2", '[dependencies]\nmemory = { path = "../../../../memory" }\n')},
        ["S1 feature-dependency: crates/target/Cargo.toml lists feature crate 'memory'"])


def main():
    if not base.archlint_slices.available():
        print("archlint slices cases: SKIP (needs Python 3.11+ for tomllib)")
        return 0
    print("archlint slices cases:")
    with tempfile.TemporaryDirectory() as tmp:
        for test in (test_db_visibility, test_db_visibility_by_module, test_db_visibility_scope,
                     test_db_through_imported_name, test_matches_reference_db_items, test_renames,
                     test_sql_outside_db, test_sql_first_segment, test_sql_any_segment, test_sql_key_in_braced_use,
                     test_unreadable_manifests, test_roles, test_members, test_member_resolution, test_member_named_target):
            test(tmp)
    print("RESULT:", "PASS" if not base.FAILURES else f"FAIL ({base.FAILURES})")
    return 1 if base.FAILURES else 0


if __name__ == "__main__":
    sys.exit(main())

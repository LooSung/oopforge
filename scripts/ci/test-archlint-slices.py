#!/usr/bin/env python3
"""Self-test for `archlint.py slices` (archlint_slices.py) and the layered skip, on temp-dir fixtures."""
import contextlib
import io
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import archlint  # noqa: E402
import archlint_slices  # noqa: E402

FAILURES = []
TABLE = ('[workspace.metadata.domainforge]\nstructure = "slices"\ndomain = ["crates/domain"]\n'
         'features = ["crates/calculation", "crates/memory"]\ncomposition = ["crates/server"]\ndomain_allow = []\n')
ROOT = ('[workspace]\nresolver = "3"\nmembers = ["crates/*"]\n\n[workspace.dependencies]\n'
        'domain = { path = "crates/domain" }\ncalc = { path = "crates/calculation", package = "calculation" }\n\n')


def package(name, body=""):
    return f'[package]\nname = "{name}"\nversion = "0.1.0"\n\n{body}'


CLEAN = {
    "Cargo.toml": ROOT + TABLE,
    "crates/domain/Cargo.toml": package("domain", '[dependencies]\nthiserror = "2"\n'),
    "crates/domain/src/lib.rs": "pub mod register;\n",
    "crates/web/Cargo.toml": package("web", '[dependencies]\ndomain = { workspace = true }\naxum = "0.8"\n'),
    "crates/store/Cargo.toml": package("store", '[dependencies]\nsqlx = "0.9"\n'),
    "crates/store/src/lib.rs": "pub use sqlx::SqlitePool;\n",
    "crates/calculation/Cargo.toml": package(
        "calculation", '[dependencies]\ndomain = { workspace = true }\nweb = { path = "../web" }\nsqlx = "0.9"\n'
                       '[dev-dependencies]\ncalculation = { path = ".", features = ["test-util"] }\n'),
    "crates/calculation/src/lib.rs": "mod app;\npub mod http;\npub use app::CalculationService;\n",
    "crates/calculation/src/app.rs": ("mod db;\nmod service;\npub use service::CalculationService;\n"
                                      "#[cfg(test)]\nmod tests {\n    use sqlx::Row;\n    pub mod db {}\n}\n"),
    "crates/calculation/src/app/db.rs": "use sqlx::SqlitePool;\npub struct Store(SqlitePool);\n",
    "crates/calculation/src/app/db/rows.rs": "pub fn read(row: &sqlx::sqlite::SqliteRow) {}\n",
    "crates/calculation/src/app/service.rs": "pub struct CalculationService;\n",
    "crates/calculation/src/http.rs": ('// sqlx::query lives in app::db\nconst NOTE: &str = "use sqlx::Row; pub mod db;";\n'
                                       "use crate::app::CalculationService;\n"),
    "crates/calculation/src/http_tests.rs": "use sqlx::Row;\nmod db;\n",
    "crates/calculation/src/fixtures.rs": "#![cfg(test)]\nuse sqlx::Row;\n",
    "crates/calculation/tests/db.rs": "use sqlx::Row;\n",
    "crates/memory/Cargo.toml": package("memory", '[dependencies]\ndomain = { workspace = true }\nweb = { path = "../web" }\n'),
    "crates/memory/src/lib.rs": "mod app;\npub mod http;\n",
    "crates/memory/src/app.rs": "pub struct MemoryService;\n",
    "crates/server/Cargo.toml": package(
        "server", '[dependencies]\ncalc = { workspace = true }\nmemory = { path = "../memory" }\n'
                  '[dev-dependencies]\ncalculation = { path = "../calculation" }\n'),
    "crates/server/src/lib.rs": "pub fn compose() {}\n",
    "target/debug/Cargo.toml": "[workspace.metadata.domainforge]\nstructure = 1\n",
}
PLANTED = {
    "crates/memory/Cargo.toml": package("memory", '[dependencies]\ncalc = { workspace = true }\nstore = { path = "../store" }\n'),
    "crates/web/Cargo.toml": package(
        "web", "[target.'cfg(unix)'.dev-dependencies]\nmemory = { path = \"../memory\" }\n"
               '[build-dependencies]\nshortcut = { path = "../calculation", package = "calculation" }\n'),
    "crates/domain/Cargo.toml": package(
        "domain", '[dependencies]\nserde = "1"\nweb = { path = "../web" }\n[dev-dependencies]\ntokio = "1"\n'
                  '[build-dependencies]\nasync_trait = { package = "async-trait", version = "0.1" }\n'),
    "crates/calculation/src/app.rs": "pub(crate) mod db;\npub use self::db::Store;\npub(super) use db::{rows::read};\n",
    "crates/calculation/src/http.rs": "use sqlx::Row;\n",
    "crates/memory/src/lib.rs": "mod app;\npub mod http;\nmod db;\n",
    "crates/memory/src/db.rs": "pub struct Store;\n",
    "crates/memory/src/http.rs": "mod cache {\n    mod db {}\n}\nfn f() -> ::sqlx::Result<()> { Ok(()) }\n",
    "crates/memory/src/app.rs": "pub mod db;\npub struct MemoryService;\n",
    "crates/memory/src/app/db.rs": "use sqlx::Row;\n",
}
EXPECTED_PLANTED = [
    "S1 feature-dependency: crates/memory/Cargo.toml lists feature crate 'calculation'",
    "S1 feature-dependency: crates/web/Cargo.toml lists feature crate 'memory'",
    "S1 feature-dependency: crates/web/Cargo.toml lists feature crate 'calculation'",
    "S2 domain-dependency: crates/domain/Cargo.toml lists 'serde'",
    "S2 domain-dependency: crates/domain/Cargo.toml lists 'web'",
    "S2 domain-dependency: crates/domain/Cargo.toml lists 'tokio'",
    "S2 domain-dependency: crates/domain/Cargo.toml lists 'async_trait'",
    "S3 db-visibility: crates/calculation/src/app.rs declares mod app::db with 'pub(crate)'",
    "S3 db-visibility: crates/calculation/src/app.rs re-exports app::db::Store with 'pub use'",
    "S3 db-visibility: crates/calculation/src/app.rs re-exports app::db::rows::read with 'pub(super) use'",
    "S3 db-visibility: crates/memory/src/lib.rs declares mod db outside app",
    "S3 db-visibility: crates/memory/src/http.rs declares mod http::cache::db outside app",
    "S3 db-visibility: crates/memory/src/app.rs declares mod app::db with 'pub'",
    "S4 sql-outside-db: crates/calculation/src/http.rs names sqlx",
    "S4 sql-outside-db: crates/memory/src/http.rs names sqlx",
]


def write_tree(base, files):
    for rel, text in files.items():
        path = os.path.join(base, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as fh:
            fh.write(text)
    return base


def check(name, ok):
    print(f"  [{'PASS' if ok else 'FAIL'}] {name}")
    if not ok:
        FAILURES.append(name)


def expect_exact(name, mode, root, want):
    got = sorted(archlint.lint(mode, root))
    ok = got == sorted(want)
    print(f"  [{'PASS' if ok else 'FAIL'}] {name}: {len(got)} violations, expected {len(want)}")
    if not ok:
        FAILURES.append(name)
        print("    got:", got)


def run_main(argv):
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = archlint.main(["archlint.py", *argv])
    return code, out.getvalue() + err.getvalue()


def test_clean_and_planted(tmp):
    clean = write_tree(os.path.join(tmp, "clean"), CLEAN)
    expect_exact("clean workspace (db-less feature, shared sqlx store, self dev-dependency, tests skipped)",
                 "slices", clean, [])
    planted = write_tree(os.path.join(tmp, "planted"), {**CLEAN, **PLANTED})
    expect_exact("planted S1 (key, workspace package, target dev, build package) to S4", "slices", planted,
                 EXPECTED_PLANTED)
    check("CLI exits 0 clean, 1 on violations", run_main(["slices", clean])[0] == 0 == run_main(["slices", planted])[0] - 1)


S0_CASES = [
    ("no table", '[workspace]\nmembers = []\n', "Cargo.toml has no [workspace.metadata.domainforge] table; "
                                                  "searched every Cargo.toml under the root"),
    ("unknown key", TABLE + 'layers = []\n', "Cargo.toml unknown key 'layers'"),
    ("type error", TABLE.replace('domain = ["crates/domain"]', 'domain = "crates/domain"'),
     "Cargo.toml 'domain' must be a list of strings"),
    ("structure not slices", TABLE.replace('"slices"', '"layered"'), "Cargo.toml 'structure' must be \"slices\""),
    ("listed path without Cargo.toml", TABLE.replace('"crates/memory"', '"crates/missing"'),
     "Cargo.toml lists 'crates/missing' under 'features', which has no Cargo.toml"),
    ("missing key and empty list", TABLE.replace('composition = ["crates/server"]\n', "").replace(
        'features = ["crates/calculation", "crates/memory"]', "features = []"),
     "Cargo.toml missing key 'composition'", "Cargo.toml 'features' must list at least one crate"),
]


def test_s0(tmp):
    for index, (name, table, *reasons) in enumerate(S0_CASES):
        files = {**CLEAN, "Cargo.toml": ROOT + table if "domainforge" in table else table}
        root = write_tree(os.path.join(tmp, f"s0-{index}"), files)
        expect_exact(f"S0 {name}", "slices", root, [f"S0 config: {reason}" for reason in reasons])
    broken = write_tree(os.path.join(tmp, "s0-toml"), {**CLEAN, "Cargo.toml": ROOT + TABLE + "domain = [\n"})
    got = archlint.lint("slices", broken)
    check("S0 invalid TOML that names the table",
          len(got) == 1 and got[0].startswith("S0 config: Cargo.toml is not valid TOML ("))


def test_domain_allow(tmp):
    serde = package("domain", '[dependencies]\nserde = "1"\nserde_json = "1"\n')
    allow_serde = TABLE.replace("domain_allow = []", 'domain_allow = ["serde"]')
    root = write_tree(os.path.join(tmp, "allow"), {**CLEAN, "Cargo.toml": ROOT + allow_serde,
                                                   "crates/domain/Cargo.toml": serde})
    expect_exact("domain_allow 'serde' passes serde, not serde_json", "slices", root,
                 ["S2 domain-dependency: crates/domain/Cargo.toml lists 'serde_json'"])
    both = TABLE.replace("domain_allow = []", 'domain_allow = ["serde", "serde-json"]')
    write_tree(root, {"Cargo.toml": ROOT + both})
    expect_exact("domain_allow passes both, '-' and '_' as one", "slices", root, [])


PER_FEATURE = {
    "Cargo.toml": ('[workspace]\nmembers = ["crates/*"]\n\n[workspace.metadata.domainforge]\nstructure = "slices"\n'
                   'domain = ["crates/pricing-core", "crates/contracts"]\nfeatures = ["crates/pricing", "crates/billing"]\n'
                   'composition = ["crates/server"]\n'),
    "crates/contracts/Cargo.toml": package("contracts"),
    "crates/pricing-core/Cargo.toml": package("pricing-core", '[dependencies]\ncontracts = { path = "../contracts" }\n'
                                                              'regex = "1"\nbigdecimal = "0.4"\n'),
    "crates/pricing/Cargo.toml": package("pricing", '[dependencies]\npricing_core = { path = "../pricing-core", '
                                                    'package = "pricing-core" }\n'),
    "crates/billing/Cargo.toml": package("billing", '[dependencies]\ncontracts = { path = "../contracts" }\n'),
    "crates/billing/src/lib.rs": "mod app;\n",
    "crates/billing/src/app/mod.rs": "mod db;\npub(crate) use self::db::Ledger as _Unused;\n",
    "crates/billing/src/app/db/mod.rs": "pub struct Ledger(sqlx::SqlitePool);\n",
    "crates/server/Cargo.toml": package("server", '[dependencies]\npricing = { path = "../pricing" }\n'),
}


def test_per_feature_core(tmp):
    root = write_tree(os.path.join(tmp, "cores"), {k: v for k, v in PER_FEATURE.items() if "billing/src/app" not in k})
    expect_exact("per-feature cores: core lists contract crate and pure crates", "slices", root, [])
    write_tree(root, {"crates/contracts/Cargo.toml": package("contracts", '[dependencies]\nbilling = { path = "../billing" }\n'),
                      "crates/billing/src/app/mod.rs": PER_FEATURE["crates/billing/src/app/mod.rs"],
                      "crates/billing/src/app/db/mod.rs": PER_FEATURE["crates/billing/src/app/db/mod.rs"]})
    expect_exact("contract crate listing a feature is S1 and S2; app/mod.rs root and app/db/ dir read", "slices", root, [
        "S1 feature-dependency: crates/contracts/Cargo.toml lists feature crate 'billing'",
        "S2 domain-dependency: crates/contracts/Cargo.toml lists 'billing'",
        "S3 db-visibility: crates/billing/src/app/mod.rs re-exports app::db::Ledger with 'pub(crate) use'"])


def test_layered_skips_slices(tmp):
    mono = os.path.join(tmp, "mono")
    write_tree(os.path.join(mono, "apps", "api"), CLEAN)
    write_tree(mono, {"services/legacy/src/controller/order.rs": "use crate::service::OrderService;\n",
                      "services/legacy/src/service/order.rs": "pub struct OrderService;\n",
                      "services/legacy/src/order_service.rs": "pub struct Stray;\n"})
    expect_exact("layered skips slices app/service.rs, still reads the rest of the monorepo", "layered", mono,
                 ["L1 misplaced: services/legacy/src/order_service.rs should be under service/"])
    expect_exact("layered on the slices root itself is empty", "layered", os.path.join(mono, "apps", "api"), [])


def test_without_tomllib(tmp):
    root = write_tree(os.path.join(tmp, "old-python"), CLEAN)
    saved = sys.modules.get("tomllib")
    sys.modules["tomllib"] = None
    try:
        code, text = run_main(["slices", root])
        layered = archlint.lint("layered", root)
        cqrs = archlint.lint("cqrs", root)
    finally:
        sys.modules.pop("tomllib")
        if saved is not None:
            sys.modules["tomllib"] = saved
    check("Python < 3.11: slices exits 2 with the message; layered (without the skip) and cqrs still run",
          code == 2 and archlint_slices.NEEDS_TOMLLIB in text and cqrs == []
          and any("crates/calculation/src/app/service.rs" in v for v in layered))


def main():
    if not archlint_slices.available():
        print("archlint slices self-test: SKIP (needs Python 3.11+ for tomllib)")
        return 0
    print("archlint slices self-test:")
    with tempfile.TemporaryDirectory() as tmp:
        for test in (test_clean_and_planted, test_s0, test_domain_allow, test_per_feature_core,
                     test_layered_skips_slices, test_without_tomllib):
            test(tmp)
    print("RESULT:", "PASS" if not FAILURES else f"FAIL ({FAILURES})")
    return 1 if FAILURES else 0


if __name__ == "__main__":
    sys.exit(main())

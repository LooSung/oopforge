---
name: lint-enforcement-rust-slices
description: Enforce a rust-axum-slices workspace — the roles table in the root Cargo.toml, archlint slices S0 to S4, the boundaries.rs cargo tests, how the domain review reads the workspace, seeded violations, and the CI commands.
tags: [lint, ci, rust, axum, slices]
stability: experimental
---

# Lint Enforcement — Rust Axum slices

## When to use

For a `rust-axum-slices` workspace (`lang/rust-axum-slices.md`), right after
the skeleton. The two layers of `skeleton/lint-enforcement-rust.md` stay:
archlint and the domain review as the fast stdlib gate, cargo tests and Clippy
as the standard tools, with the Clippy settings of that file plus the one below.
From `examples/calculator-rust-slices/`, copy `crates/server/tests/boundaries.rs`
and `crates/server/tests/slices/mod.rs` (`boundaries.rs` declares `mod slices;`)
and change only crate names.

```toml
# root Cargo.toml: the shared template plus one lint
[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
allow_attributes_without_reason = "deny"   # every #[allow] and #[expect] gives a reason
```

## The roles table

```toml
# root Cargo.toml
[workspace.metadata.domainforge]
structure = "slices"                               # required; the only value
domain = ["crates/domain"]                         # required, one or more
features = ["crates/calculation", "crates/memory"] # required, one or more
composition = ["crates/server"]                    # required; the crates that may list features
domain_allow = []                                  # optional: framework crates the domain may use, e.g. "serde"
```

- Paths are relative to the folder of that `Cargo.toml`. A member in no list
  is a shared crate (`web`, `store`). The per-feature core variant lists every
  core, and any contracts crate without I/O, under `domain`.
- archlint and the review read the table with `tomllib`, Python 3.11 or later.
  On an older Python `archlint.py slices` prints
  `archlint: slices needs Python 3.11+` and exits 2, the review skips the
  slices checks, and `layered` and `cqrs` still run.
- `boundaries.rs` reads the same table from the `metadata` of `cargo metadata`.

## archlint slices

`python3 scripts/ci/archlint.py slices <workspace-root>` reads every
`Cargo.toml` under the root that holds the table, skipping `target/`.

| Code | Reported | Message |
|---|---|---|
| `S0` | no table anywhere, an unknown key, a wrong type, `structure` other than `slices`, a listed path without a `Cargo.toml`, a crate listed in two roles, a `Cargo.toml` that is not valid TOML | `S0 config: <Cargo.toml> <reason>` |
| `S1` | a member outside `composition` lists a feature crate — by key, through `package` renames, or by `path` targets — in `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`, or `[target.*]` | `S1 feature-dependency: <crate>/Cargo.toml lists feature crate '<name>'` |
| `S2` | a domain crate lists a workspace crate that is not domain (`package` renames and `path` targets resolved), or a framework crate (dev included): the review's framework list minus `domain_allow`. It catches only the listed framework crates | `S2 domain-dependency: <crate>/Cargo.toml lists '<dep>'` |
| `S3` | in a feature crate: `mod db` with `pub` or `pub(..)` in the `app` root (`src/app.rs`, `src/app/mod.rs`), a `pub` or `pub(..)` `use … db::` there, or a `db` module outside `app`. A feature without `db` passes | `S3 db-visibility: <file> <reason>` |
| `S4` | `sqlx::` or `use sqlx` in a file under the feature crate's `src/`, outside `src/app/db.rs` and `src/app/db/`; `build.rs`, `benches/`, and `examples/` are not read | `S4 sql-outside-db: <file> names sqlx` |

- Test code is skipped as in the other Rust modes: `tests/`, test files, and
  `#[cfg(test)]` modules.
- `S2` is a deny-list, because a pure core may use crates such as `regex`; an
  I/O crate it does not list, such as `rusqlite`, passes it. The strict
  allow-list is the project's `boundaries.rs`; the reference allows none.
- `layered` skips the `.rs` files of a slices workspace, so a monorepo with a
  `controller/` elsewhere does not report `app/service.rs` as misplaced.

## Cargo tests: `boundaries.rs`

`crates/server/tests/boundaries.rs` reads
`cargo metadata --no-deps --offline` and the sources:

1. `domain_has_no_dependencies`, dev-dependencies included.
2. `features_never_depend_on_each_other` and `only_server_depends_on_features`,
   with the roles read from the table.
3. `db_is_a_private_module_of_app`: `mod db;` without `pub`, and no
   `pub use db::` in the `app` root.
4. `sqlx_appears_only_in_app_db_of_a_feature`.
5. `every_member_inherits_the_workspace_lints`.
6. A self-check: each check is a pure function over text, fed one seeded
   violation per rule.

## Domain review in a slices workspace

The review reads the `Cargo.toml` files above each changed `.rs` file, at head
and at base. Outside a workspace with the table, `skeleton/lint-enforcement-rust.md`
holds unchanged; inside it:

| Rule | Reading |
|---|---|
| domain file | under `src/` of a crate listed in `domain`, and nothing else: a `/domain/` folder that is not listed is not domain |
| `DOMAIN_FRAMEWORK_IMPORT` | the framework list of `skeleton/lint-enforcement-rust.md` minus `domain_allow` |
| `PUBLIC_MUTABLE_DOMAIN_FIELD` | a `pub` field on a guarded struct only: one with a private field (`pub(crate)` counts as private), or, in the same file, an inherent `impl` fn returning `Result<Self \| Name, _>` or `Option<Self \| Name>`, or an `impl TryFrom<..>` or `impl FromStr` for it. A plain record is not reported; a factory behind a `Result` alias, in a free function, or in another file is not seen |
| `ARCHLINT_SLICES_CONFIG`, `ARCHLINT_FEATURE_DEPENDENCY`, `ARCHLINT_DOMAIN_DEPENDENCY`, `ARCHLINT_DB_VISIBILITY`, `ARCHLINT_SQL_OUTSIDE_DB` | `S0` to `S4`, run when a `Cargo.toml` holds the table |
| `METHOD_TOO_LONG`, `FILE_TOO_LONG` | as in `skeleton/lint-enforcement-rust.md` |

## Prove the rules fire

A rule that never failed is unverified. Seed each violation in a copy of the
reference, watch it fail, and remove it:

| Seed | archlint | `boundaries.rs` or the compiler |
|---|---|---|
| `pub mod db;`, `pub(crate) mod db;`, or `pub use db::Store;` in `app.rs` | `S3` | `db_is_a_private_module_of_app` |
| `calculation` in the `[dependencies]` of `memory` | `S1` | `features_never_depend_on_each_other` |
| `use sqlx::Row;` in `http.rs` | `S4` | `sqlx_appears_only_in_app_db_of_a_feature` |
| `serde` in the `[dependencies]` of `domain` | `S2` | `domain_has_no_dependencies` |
| `crate::app::db::..` named in `http` | — | `E0603` |
| a member without `lints.workspace = true` | — | `every_member_inherits_the_workspace_lints` |

## CI

- The `rust` job in `.github/workflows/examples.yml` runs the reference as it
  runs the other Rust references: `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets --locked -- -D warnings`, and
  `cargo test --workspace --locked`, which runs `boundaries.rs` and the SQL on
  SQLite.
- `.github/workflows/arch-lint.yml` runs
  `python3 scripts/ci/test-archlint-slices.py` and
  `python3 scripts/ci/archlint.py slices examples/calculator-rust-slices`;
  `lint.yml` runs `python3 scripts/ci/test-review-slices.py`.
- A target project runs `archlint.py slices .`, its cargo tests, and the CI
  job that runs its SQL on the engine it ships (`lang/rust-axum-slices.md`).

## Prohibited

- Widening `domain_allow`, the `boundaries.rs` allow-lists, or `composition`
  to make a build pass; move the code instead.

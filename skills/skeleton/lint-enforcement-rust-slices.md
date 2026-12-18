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
and the whole `crates/server/tests/slices/` directory (`mod.rs`, `code.rs`,
`db_items.rs`, `planted_db.rs`; `boundaries.rs` declares `mod slices;`) and
change only crate names.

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
`Cargo.toml` under the root that holds the table, skipping `target/`. A
`members` glob never matches inside the workspace's `target/` or a `target/`
that holds cargo's `CACHEDIR.TAG`, so a member folder named `target` is read.

| Code | Reported | Message |
|---|---|---|
| `S0` | no table anywhere, an unknown key, a wrong type, `structure` other than `slices`, a listed path without a `Cargo.toml`, a crate listed in two roles, a `Cargo.toml` that is not valid TOML | `S0 config: <Cargo.toml> <reason>` |
| `S1` | a member outside `composition` lists a feature crate by its `path`, directly or through `workspace = true` (`package` renames included), in `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`, or `[target.*]`; a registry crate that shares a feature's name is not one | `S1 feature-dependency: <crate>/Cargo.toml lists feature crate '<name>'` |
| `S2` | a domain crate lists a workspace crate that is not domain (`package` renames and `path` targets resolved), or a framework crate (dev included): the review's framework list minus `domain_allow`. It catches only the listed framework crates | `S2 domain-dependency: <crate>/Cargo.toml lists '<dep>'` |
| `S3` | a feature crate's `app::db` visible outside `app` (below) | `S3 db-visibility: <file> declares mod <module> outside app`, `… declares mod <module> with '<vis>'`, or `… re-exports <path> with '<vis> use\|type'` |
| `S4` | in a file under the feature crate's `src/`, outside `src/app/db.rs` and `src/app/db/`: `sqlx` as any segment of a path or `use` tree (`store::sqlx::query`), or after `extern crate`; a dependency key with `package = "sqlx"` only as a path's first segment (after an optional `::`) or a `use` tree's root (braced too), not inside a nested group (`use a::{key::x}`). `x.sqlx::<T>()` is not a path. A key named `db` makes each `db::` path an `S4`. `build.rs`, `benches/`, and `examples/` are not read | `S4 sql-outside-db: <file> names sqlx`, or `… names sqlx as '<key>'` |

- `S3` is the rule `db_items` (`crates/server/tests/slices/db_items.rs`)
  checks. It reads `src/lib.rs` and every file under `src/app/` except
  `app/db.rs` and `app/db/`, module-level items only (not in a `fn`, `impl`,
  or macro body), each from its own module: the file's plus any inline
  `mod x { }` around it. A visibility reaches outside `app` when the module
  it resolves to is not `app` or inside it: `pub`, `pub(crate)`, and
  `pub(in crate)` always; `pub(super)`, `pub(self)`, and `pub(in path)`
  resolve from the item's module, and a private item's scope is that module.
  So `pub(super)` counts at the top of the app root, not in `app/service.rs`,
  and a private `use` or `type` counts only in `lib.rs`.
- `S3` reports a `mod db` outside the `app` module, in any file; any `pub` on
  `mod db` at the top of the app root; below it, a `mod db` that reaches
  outside `app`; a `use` that reaches outside `app` and names `app::db` or a
  path in it (`pub use db;`, `self::db as x`, `super::db::X`,
  `crate::app::{db::X}`, `db::*`); a `type` that reaches outside `app` and
  names a path through `app::db` anywhere after `=`, generics and fn-pointer
  signatures included (`Vec<db::Row>`, `fn(&db::Store) -> db::Row`). A
  lifetime `'db`, a parameter or field named `db` without `::`, and a path
  through another crate (`store::db::Db`, `::db::Pool`) are not paths to it.
- In a module under `app`, a path whose first segment is `db` is `app::db`,
  as `use super::db;` makes it, so `use super::db;` then `pub use db::Store;`
  in `app/service.rs` is reported. A child `mod db` of an `app` file named
  as `db::X` is reported too, a false positive kept for that catch, and so is
  another crate's module imported as `db` (`use store::db;` then
  `pub type Pool = db::Pool;`): import it as `store_db` instead.
- Where `S3` and `db_items` differ: `S3` reads a `type` to its `;` outside
  brackets (`fn([u8; 4]) -> db::Store`), where `db_items` stops at the first
  `;`, but `S3` stops at a `{` inside `<>` (`Foo<{ N }, db::X>`), which
  `db_items` reads past; and `db_items` reports items inside an inline
  `mod db { }` of `app`, which `S3` skips as both skip `app/db.rs`, and inside
  a `#[cfg(test)]` module, which `S3` skips as test code, so a test-only
  re-export fails `boundaries.rs` alone.
- Test code is skipped as in the other Rust modes: `tests/`, test files, and
  `#[cfg(test)]` module blocks. A `#[cfg(test)] mod db;` that loads a file is
  read, so outside `app` it is an `S3`.
- `S2` is a deny-list, because a pure core may use crates such as `regex`; an
  I/O crate it does not list, such as `rusqlite`, passes it. The strict
  allow-list is the project's `boundaries.rs`; the reference allows none.
- `layered` skips the `.rs` files of a slices workspace, so a monorepo with a
  `controller/` elsewhere does not report `app/service.rs` as misplaced.

## Cargo tests: `boundaries.rs`

`crates/server/tests/boundaries.rs` reads
`cargo metadata --no-deps --offline` and the sources:

1. `domain_has_no_dependencies`, dev-dependencies included, and
   `shared_crates_keep_to_their_lists` for `web` and `store`.
2. `features_never_depend_on_each_other` and `only_server_depends_on_features`,
   with the roles read from the table.
3. `db_is_a_private_module_of_app`: `mod db;` without `pub` in the `app` root,
   none of the `S3` items above in `lib.rs` or an `app` file (`db_items`), no
   `mod db` in `lib.rs`, and no `src/db.rs` or `src/db/`.
4. `sqlx_appears_only_in_app_db_of_a_feature`, over every member but `store`:
   any identifier `sqlx`, so stricter than `S4` on paths, and blind to a
   renamed key.
5. `every_member_inherits_the_workspace_lints`.
6. `every_role_path_names_one_member`. A role path matches a member as cargo
   matches it (`./crates/domain/` is `crates/domain`), and every check on the
   workspace fails first when a role path names no member, so none passes by
   reading nothing.
7. Self-checks: each check is a pure function over text, fed seeded
   violations; `slices/planted_db.rs` holds the `db` cases beyond the app root.

## Domain review in a slices workspace

The review reads the `Cargo.toml` files above each changed `.rs` file, at head
and at base. Outside a workspace with the table, `skeleton/lint-enforcement-rust.md`
holds unchanged; inside it:

| Rule | Reading |
|---|---|
| domain file | under `src/` of a crate listed in `domain`, and nothing else: a `/domain/` folder that is not listed is not domain |
| `DOMAIN_FRAMEWORK_IMPORT` | the framework list of `skeleton/lint-enforcement-rust.md` minus `domain_allow` |
| `PUBLIC_MUTABLE_DOMAIN_FIELD` | a `pub` field on a guarded struct only: one with a private field (`pub(crate)` counts as private), or, in the same file, an inherent `impl` fn returning `Result<Self \| Name, _>` or `Option<Self \| Name>`, or an `impl TryFrom<..>` or `impl FromStr` for it. A plain record is not reported; a factory behind a `Result` alias, in a free function, or in another file is not seen, and an `impl a::Name` guards the file's struct of that name only when the written path ends in its module, or when the struct is at the top of the file |
| `ARCHLINT_SLICES_CONFIG`, `ARCHLINT_FEATURE_DEPENDENCY`, `ARCHLINT_DOMAIN_DEPENDENCY`, `ARCHLINT_DB_VISIBILITY`, `ARCHLINT_SQL_OUTSIDE_DB` | `S0` to `S4`, run when a `Cargo.toml` holds the table. A finding is new when its item is: the crate (`S1`, `S2`), the module or path (`S3`), the renamed key (`S4`), the first quoted key or path (`S0`). A second item in a file is new; the same item with other wording or visibility is not, so in one file a `declares mod` and a `re-exports` of `app::db`, or a `type` and a `use` of one path, are one item |
| `METHOD_TOO_LONG`, `FILE_TOO_LONG` | as in `skeleton/lint-enforcement-rust.md` |

## Prove the rules fire

A rule that never failed is unverified. Seed each violation in a copy of the
reference, watch it fail, and remove it:

| Seed | archlint | `boundaries.rs` or the compiler |
|---|---|---|
| `pub mod db;`, `pub(crate) mod db;`, or `pub use db::Store;` in `app.rs` | `S3` | `db_is_a_private_module_of_app` |
| `pub use super::db::Store;` in `app/service.rs` | `S3` | `db_is_a_private_module_of_app` |
| `use super::db;` then `pub use db::Store;` in `app/service.rs` | `S3` | `db_is_a_private_module_of_app` |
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
  `python3 scripts/ci/test-archlint-slices.py`,
  `python3 scripts/ci/test-archlint-slices-cases.py`, and
  `python3 scripts/ci/archlint.py slices examples/calculator-rust-slices`;
  `lint.yml` runs `python3 scripts/ci/test-review-slices.py` and
  `python3 scripts/ci/test-review-slices-cases.py`.
- A target project runs `archlint.py slices .`, its cargo tests, and the CI
  job that runs its SQL on the engine it ships (`lang/rust-axum-slices.md`).

## Prohibited

- Widening `domain_allow`, the `boundaries.rs` allow-lists, or `composition`
  to make a build pass; move the code instead.

---
name: lint-enforcement-rust
description: Enforce Rust Axum boundaries with cargo tests — cargo metadata for the hexagonal workspace, a source scan for layered modules — and the code-level Hard Rules with Cargo lints and Clippy, on top of archlint and the domain review.
tags: [lint, ci, rust, axum, layered, hexagonal]
stability: experimental
---

# Lint Enforcement — Rust Axum

## When to use

For a `rust-axum-*` stack, right after the skeleton. It uses the same two
layers as `lint-enforcement.md`:

1. **Fast stdlib gate** — `scripts/ci/archlint.py layered|cqrs|slices` and the domain
   review read `.rs` files.
2. **Standard tools** — cargo itself: a boundary test inside `cargo test` (the
   ArchUnit and import-linter role) and Clippy configured in Cargo `[lints]`.

Do not invent a tool. Copy the matching files and change only crate and
module names.

## Canonical templates

| Stack | Canonical files | Enforced |
|---|---|---|
| `rust-axum-layered` | `examples/calculator-rust-layered/tests/architecture.rs`, `Cargo.toml` `[lints]`, `clippy.toml` | each layer names only lower layers; no framework crate path in `domain/` |
| `rust-axum-hexagonal` | `examples/calculator-rust-hexagonal/crates/app/tests/boundaries.rs`, the root `Cargo.toml` `[workspace.lints]`, `clippy.toml` | `domain` → `thiserror`, `uuid`; `application` → `domain` and those two; only `app` → `adapters`; every member inherits the lints |
| CQRS variant | `examples/calculator-rust-hexagonal-cqrs/crates/app/tests/boundaries.rs` | the same, plus `command` and `query` never name each other |
| `rust-axum-slices` | `examples/calculator-rust-slices/crates/server/tests/boundaries.rs` and the `crates/server/tests/slices/` directory (`mod.rs`, `code.rs`, `db_items.rs`, `planted_db.rs`), the root `Cargo.toml` `[workspace.metadata.domainforge]` and `[workspace.lints]`, `clippy.toml` | `domain` lists nothing; no feature names another; `db` is private to `app`; `sqlx` only in `app::db` (`skeleton/lint-enforcement-rust-slices.md`) |

## Crate boundaries: `cargo metadata`

A workspace crate can only import what its manifest lists, so the manifest is
the boundary. `boundaries.rs` reads every member's manifest:

```rust
const DOMAIN_ALLOWED: &[&str] = &["thiserror", "uuid"];

fn packages() -> Vec<Value> {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--no-deps", "--offline"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo metadata runs");
    // each package's "dependencies" array names its direct dependencies
}
```

- `--no-deps` lists the members only; each `dependencies` array also holds
  dev-dependencies (`"kind": "dev"`), so a test crate added to `domain` fails
  the rule too.
- A seeded `axum` in `domain` fails with
  `domain depends on ["axum"]; allowed: ["thiserror", "uuid"]`.
- `every_member_inherits_the_workspace_lints` reads each `manifest_path` and
  accepts `[lints]` + `workspace = true` or `lints.workspace = true`; a member
  without it fails the test by name.

## Layered modules: a source scan

`cargo metadata` cannot see the modules of one crate, and any module may write
`crate::repository`. `tests/architecture.rs` reads `src/<layer>.rs` and every
file under `src/<layer>/`:

- Forbidden names: `controller` → `repository`; `service` → `controller`;
  `repository` → `controller`, `service`; `domain` → all three, plus `axum`,
  `serde`, `serde_json`, `tokio`, `tower`, `tower_http`, `tracing`, `utoipa`,
  `utoipa_axum`.
- A name counts as a path segment (`crate::repository::X`, `repository::`) or
  anywhere in a `use` statement; text after `//` is ignored.
- A missing layer folder fails, so a rule never passes on nothing; a self-test
  proves the scan sees grouped and aliased imports.
- `FRAMEWORKS` names only the crates the layered reference uses. Add each crate
  the project brings in — `sqlx`, `jiff`, `async_trait`, `reqwest` — or the
  scan lets it into `domain/`.

## archlint for `.rs`

`archlint.py` reads `.rs` files through `archlint_rust.py`:

- **layered** — a layer is a directory module; `src/controller.rs` beside
  `src/controller/` belongs to it. Only a file's own folder counts, so keep
  layer folders flat. A file named for a role (`*controller*`,
  `*service*`, `*repository*`) outside that folder is `L1 misplaced`; one
  folder with two roles is `L1 flat-package`. A controller file that names the
  repository module by any path (`crate::`, `super::`, `<crate>::`, or a
  `repository` segment in a `use`) is `L2 controller->repository`.
- **cqrs** — `*query_service.rs`: no `save(`, `delete(`, `update(`,
  `insert(`, `persist(`, `store(`, or `remove(` — a call or a `fn` of that
  name — and no `&mut self` (`C1`).
  `*command_service.rs`: a `pub` or `pub(..)` fn, or any fn directly in an
  `impl Trait for Type`, returns no type ending in `Response`, `Summary`,
  `Dto`, `View`, or `ReadModel`, also inside `Result` or `Option` (`C2`). A fn
  without `->` returns `()` and passes.
- Skipped: `target/`, `tests/`, `tests.rs`, `*_test.rs`, `*_tests.rs`, files
  with `#![cfg(test)]`, and `#[cfg(test)] mod` blocks. Comments, strings, and
  char literals are blanked first.
- `layered` is for a layered tree only: on the hexagonal `crates/` it reports
  `calculator_controller.rs` and `calculation_repository.rs` as misplaced.

```bash
python3 scripts/ci/archlint.py layered examples/calculator-rust-layered/src
python3 scripts/ci/archlint.py cqrs \
  examples/calculator-rust-hexagonal-cqrs/crates/application/src
```

## Clippy

```toml
# root Cargo.toml (a single package writes [lints.rust] and [lints.clippy])
[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"   # outside tests, one item may carry a reasoned #[expect]: see below

# every member's Cargo.toml
[lints]
workspace = true
```

```toml
# clippy.toml
allow-unwrap-in-tests = true
allow-expect-in-tests = true
```

- Lints live in Cargo, not in `#![deny(..)]` at the top of `lib.rs`: a crate
  attribute does not reach `tests/`.
- A member without `lints.workspace = true` gets no lints, and
  `-D warnings` still passes; the boundary test is what catches it.
- A `tests/*.rs` file of a workspace member whose helper functions unwrap
  starts with `#![allow(clippy::unwrap_used, clippy::expect_used)]`; under
  `allow_attributes_without_reason` it needs `reason = ".."`.
- Outside tests, one item may carry a reasoned
  `#[expect(clippy::expect_used, reason = "<why this cannot fail>")]`; an
  `expect` without such an attribute, or the attribute without `reason`, is
  not. Clippy enforces the `reason` only where
  `allow_attributes_without_reason = "deny"` is set — the slices reference and
  its template (`skeleton/lint-enforcement-rust-slices.md`); otherwise a
  reviewer checks it. That lint also asks a reason on every `#[allow]`, test
  files included.
- Run `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`
  (`--workspace` and `--all` for hexagonal and slices).

## Domain review for `.rs`

`scripts/ci/review` reads Rust with the same lexer as archlint:

| Rule | Rust reading |
|---|---|
| `DOMAIN_FRAMEWORK_IMPORT` | in a file under a `domain/` folder or named `domain.rs`: a `use` or `extern crate` of, or any path into, `axum`, `axum_extra`, `tower`, `tower_http`, `hyper`, `tokio`, `sqlx`, `sea_orm`, `diesel`, `serde`, `serde_json`, `utoipa`, `async_trait`, `reqwest`, `tracing`, or `tracing_subscriber`; `#[derive(serde::Serialize)]` counts, a local variable named `tower` does not |
| `PUBLIC_MUTABLE_DOMAIN_FIELD` | a named field (`Struct.field`) or tuple field (`Money.0`) on any struct in a domain file — Aggregate, value object, or event — whose visibility reaches beyond the domain module: plain `pub` everywhere; in a layered domain also `pub(crate)`, `pub(in crate)`, and `super` paths that climb out of `domain` (`pub(super)` in `src/domain.rs` or `src/domain/mod.rs`, `pub(in super::super)` in `src/domain/x.rs`). Only `src/domain.rs` and `src/domain/` directly under `src/` are layered; a feature-nested `src/orders/domain/` is not, and a hexagonal `domain/src/` crate keeps restricted `pub(..)` inside the domain. `pub(in crate::domain)` and a path that is not an ancestor module are not reported. Widening `pub(crate)` to `pub` is a new finding. The path rule assumes standard module files (no `#[path]`), and macro expansion is not seen. In a `rust-axum-slices` workspace the reading is in `skeleton/lint-enforcement-rust-slices.md` |
| `METHOD_TOO_LONG` | a `fn` with a body over 20 lines, from the `fn` line to its closing brace; a trait fn ending in `;` is not measured. A `fn` whose body is one match table (one `match` that maps each case in an arm of one or two lines; the exact reading is in `scripts/ci/review/method_length.py`) is skipped. The review cannot see ported code that follows a baseline line for line; the PR says so |
| `FILE_TOO_LONG` | over 300 lines |
| archlint | `layered` when a `controller/` folder exists, `cqrs` when a `*command_service.rs` or `*query_service.rs` does, `slices` when a `Cargo.toml` holds `[workspace.metadata.domainforge]` |

Test-only files, `#[cfg(test)]` modules, and paths containing `/tests/` or
`/target/` are skipped. The review never blocks; the cargo tests and Clippy
do.

## Prove the rules fire

A rule that never failed is unverified. On the layered reference each of these
fails, and passes again once removed:

1. `use crate::repository::CalculationRepository;` in a controller file:
   `tests/architecture.rs` reports `... names repository`, and archlint
   reports `L2 controller->repository`.
2. `use serde::Serialize;` and a `pub` or `pub(crate)` field in
   `src/domain/calculation.rs`: `domain_is_framework_free` fails, and the
   review reports `DOMAIN_FRAMEWORK_IMPORT` and `PUBLIC_MUTABLE_DOMAIN_FIELD`.
   The review skips `examples/`, so run it on a standalone copy of the
   reference with project-relative paths.
3. `.ok().unwrap()` in the service: Clippy fails on `unwrap_used`. Seed a
   non-literal value; `Some(1).expect(..)` trips `unnecessary_literal_unwrap`
   instead.

On the hexagonal reference, a dependency added to `domain` or a member without
`[lints] workspace = true` fails `boundaries.rs`.

## CI

- The `rust` job in `.github/workflows/examples.yml` runs each reference on
  Rust 1.100: `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets --locked -- -D warnings`, and
  `cargo test --workspace --locked`, which includes the boundary tests.
- `.github/workflows/arch-lint.yml` runs archlint `layered` on the layered
  reference's `src/`, `cqrs` on the CQRS reference's `crates/application/src`,
  and `slices` on the slices reference (`skeleton/lint-enforcement-rust-slices.md`).

## Prohibited

- Lints as crate attributes, or a member without `lints.workspace = true`.
- Widening `DOMAIN_ALLOWED` or the layer lists to make a build pass; move the
  code instead.
- `#[allow(clippy::unwrap_used)]` or `#[allow(clippy::expect_used)]` outside
  `tests/`, and an `#[expect(clippy::expect_used)]` without `reason`.

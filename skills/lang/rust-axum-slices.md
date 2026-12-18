---
name: rust-axum-slices
description: Shape a rust-axum-slices workspace — one crate per feature over a dependency-free domain crate, a private app::db that owns each feature's SQL when CI runs it on the real engine, traits only at external services and between features, one concurrency strategy per writing feature, and connect() apart from compose() in the composition crate.
tags: [rust, axum, workspace, slices, sqlx]
stability: experimental
---

# Rust Axum slices

## When to use

Use this with `lang/rust-axum.md` for a new `rust-axum-slices` project, or for
an existing workspace whose feature crates each hold an `http` module and an
`app` module with a private `db`. The stack is **experimental**, as
`lang/rust-axum.md` says. The checks are in
`skeleton/lint-enforcement-rust-slices.md`; the reference is
`examples/calculator-rust-slices`. Ports, async I/O, and the Axum traps stay in
`lang/rust-axum-ports.md` and `lang/rust-axum-traps.md`.

## Layout

```text
Cargo.toml        [workspace.metadata.domainforge], [workspace.lints], [workspace.dependencies]
crates/
├── domain/       no dependencies: value types, rules, domain errors
├── web/          ApiError + IntoResponse, extractors, panic handler
├── store/        Db: the pool behind a newtype, Db::connect(url); no schema
├── calculation/  lib.rs (prepare) · app.rs + app/db.rs (private) · http.rs + http/
├── memory/       the same, plus the contract it needs from calculation
└── server/       lib.rs (connect, compose, openapi) · contract impls · main.rs · tests/
```

Dependencies point one way: `server → feature → web, store → domain`.

- A feature crate never lists another feature crate. Only the composition
  crate lists features.
- The root `Cargo.toml` names the roles in `[workspace.metadata.domainforge]`;
  archlint, the domain review, and `boundaries.rs` read that one table
  (`skeleton/lint-enforcement-rust-slices.md`).
- **Shared domain** — one `domain` crate without dependencies and thin feature
  shells, for a small domain. The reference uses it.
- **Per-feature core** — a pure core crate per feature, each listed under
  `domain` in the table, when one feature's rules are large and overlap no
  other feature's.

## Feature crate

- `lib.rs` holds `mod app; pub mod http;` and a `pub use app::{..}` of only
  what another crate uses.
- `app` holds the use cases. `app::db` is `mod db;` — private — and holds all
  of that feature's SQL, its table definitions included.
- `http` holds the routes and the request and response types, and calls only
  `app`. An `http` that names `app::db` does not compile: `E0603`, module
  `db` is private.
- Nothing in `app` or `lib.rs` hands `db` out: no `pub` on `mod db`, and no
  `use` or `type` of a path into `app::db` with a visibility that reaches
  outside `app`. `pub(super) use super::db::Store;` in `app/service.rs` stays
  inside `app`; `pub(crate)` there does not.

## Domain crate

- The domain crate lists no dependencies in the reference. A project may allow
  `thiserror` and `uuid` as the other Rust stacks do; never a framework or I/O
  crate.
- An ID is minted outside the domain, in the feature's `app`; the domain holds
  only the newtype and its parsing.
- A struct that guards an invariant — it has a private field, or a factory
  returning `Result<Self, _>` or `Option<Self>` — keeps every field private. A
  plain record (every field `pub`, no such factory: an input bundle, a read
  model, a decision value) may live in the domain crate; it derives nothing
  from serde. Wire records stay in the feature's `http`.
- `restore` re-checks only what the database cannot hold, and only `app::db`
  calls it.

## SQL without a repository trait

A feature may keep its SQL in a concrete store type inside the private module
`app::db` and declare no repository trait, only when CI runs that SQL against
the database engine the service ships with. The reference ships SQLite and
runs it through `sqlx`; a PostgreSQL service needs PostgreSQL in CI. An
in-memory fake or a hand-written double is not SQL coverage: it checks no
column, bind order, constraint, rollback, or lock. Without that CI job, keep
the repository trait of `lang/rust-axum-ports.md`. Other stacks keep their
repository port.

- `impl From<sqlx::Error>` lives in `app::db` and logs the cause with
  `tracing::error!` before it maps to the feature error.
- One handler test seam: the real service on the real engine. Do not fill the
  missing trait with a function-pointer table or an in-memory variant of a
  product enum.
- With `sqlx` 0.9, write SQL as `&'static str` constants. A `format!` string
  compiles only inside `AssertSqlSafe`; do not build SQL at runtime.

## Traits

A trait only at an external service and for collaboration between features.
The feature that needs the data owns the contract; the composition crate
implements it by calling the owning feature's service; a failure is returned,
never turned into an empty answer. A workspace with many such contracts may
keep them in one shared contracts crate — types and traits only, no I/O —
listed under `domain` in the metadata.

The form is the default of `lang/rust-axum-ports.md`: `Arc<dyn Port>` with
`#[async_trait]`. In the reference, `memory` owns `CalculationResults`,
`server` implements it over `CalculationService`, and a failed lookup is a
500, not "not found". A fake of such a contract is a fair test double.

## Concurrency

Name one strategy per feature that writes, in its app module docs:
insert-only; conditional write with a fixed number of retries; conditional
write that rejects; or lock in a fixed order inside the transaction and then
decide. Test the conflict against the real engine.

In the reference, `calculation` is insert-only. `memory` rejects: its
`UPDATE` matches the `version` it read, and when no row changes the answer is
409 `memory_changed`, without a retry.

## Composition

- Split the composition crate's library: `connect(url)` opens the pool and
  calls each feature's `prepare` to apply its schema; `compose(db) -> Router`
  only wires. Tests call `compose` on a database they connected; only `main`
  reads the URL from the environment.
- `sqlite::memory:` is a separate database per connection. The reference's
  pool keeps one connection that never idles out or expires
  (`max_connections(1)`, `min_connections(1)`, no idle timeout, no maximum
  lifetime); a replaced connection would drop the schema and the data.

**One route table** (optional). Each feature returns its routes as one
`OpenApiRouter`; the composition crate merges them once, so the router and the
OpenAPI document come from the same table and the document builds without a
database. When the product has an access gate, apply it in that same loop so
no route is served without it. The schemas come from the types (`utoipa`).

## Typed pools (only with two or more roles)

When a service has two or more pools or database roles, make the role a type
parameter of the pool and transaction types, and add compile-fail tests that
a call through the wrong role does not build. The reference has one pool, so
this form is not built in a reference.

## Review

A slices workspace review does not report: the missing layer folders; a
missing repository trait when the SQL section's CI condition holds; `pub`
fields on a plain record.

It reports: a feature that depends on another feature; a `db` module, or a
path into it, visible outside `app`; `sqlx` outside `db`; a trait made only to swap the database for a
fake; SQL tested only against a fake; a `sqlx` cause dropped without a log.
archlint and the domain review find the first three
(`skeleton/lint-enforcement-rust-slices.md`); the rest are reviewer judgments.
When the review cannot confirm the CI job the SQL section asks for, it records
that as a finding.

## What the checks cannot see

- Per-feature table and SQL verb permissions, and lock order. They need an
  SQL parser, so they belong to a project's own check, such as a `cargo xtask`.
- SQL inside a macro.
- The review calls a struct guarded only for a private field (`pub(crate)`
  counts as private) or, in the same file, an inherent `impl` fn returning
  `Result<Self | Name, _>` or `Option<Self | Name>`, or an `impl TryFrom<..>`
  or `impl FromStr` for it. A factory behind a `Result` alias, in a free
  function, or in another file is unseen, and so is an infallible constructor
  that derives the fields.
- `S2` catches only the listed framework crates; an I/O crate such as
  `rusqlite` passes it. The strict allow-list is `boundaries.rs`.
- `S4` reads only the feature crate's `src/`, as `boundaries.rs` does: `sqlx`
  in `build.rs`, `benches/`, or `examples/` is unseen. A renamed key counts
  only as a path's first segment, so a shared crate's `pub use sqlx as
  driver;` called as `store::driver::query` is unseen by both checks.
- `S3` reads paths, not signatures: a `pub fn` or `pub` field in `app` that
  returns or holds a `db` type (`pub fn store() -> db::Store`) hands it out
  unseen. So does a chain through a name that is not `db`: a private
  `use db::Store;` or `use super::db as store;`, then `pub type Handle =
  Store;` or `pub use store::X;`. A path that starts with `db` is read as
  `app::db` anywhere under `app`, so `use super::db;` then
  `pub use db::Store;` is caught, and so is a child `mod db` of an `app`
  file re-exported as `db::X`, a false positive; so is another crate's
  module imported as `db` (`use store::db;`): import it under another name
  (`use store::db as store_db;`). An item a macro expands to
  is unseen too.
- The 20-line rule: the review skips a `fn` whose body is one match table, and
  cannot see ported code kept line for line with its baseline; say so in the PR.

## Prohibited

- A feature crate that lists another feature crate; `app::db`, or a path into
  it, visible outside `app`; `sqlx` outside `app::db`.
- In a feature whose SQL runs in CI, a trait made only to replace the database
  with a fake.
- SQL built at runtime; a `sqlx` error mapped without logging its cause.
- A serde derive in the domain crate; a `pub` field on a guarded struct.

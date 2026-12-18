# Calculator Rust Slices Example

Minimal **Axum feature-slice workspace** reference for DomainForge in Rust
(experimental, stack id `rust-axum-slices`): one crate per feature, so cargo
refuses a feature that names another. Two features share a domain crate:

- **calculation** performs a calculation and keeps it.
- **memory** is the calculator's memory register: M+ adds a kept
  calculation's result, MR reads it.

Each feature owns its tables and its SQL. The SQL runs through `sqlx` 0.9 on
SQLite, in CI and in the tests, with no service container.

## Layout

```text
Cargo.toml            workspace, [workspace.metadata.domainforge], lints, versions
crates/
├── domain/       no dependencies: Calculation, Operator, CalculationId, Register, DomainError
├── web/          ApiError and its JSON body, JsonObject, ParsedPath, catch_panics
├── store/        Db: the SQLite pool, one connection that never expires; no schema
├── calculation/  lib.rs · app.rs (CalculationService) · app/db.rs (private SQL) · http.rs + http/
├── memory/       lib.rs · app.rs (MemoryService, trait CalculationResults) · app/db.rs · http.rs + http/
└── server/       lib.rs (connect, compose, openapi) · results.rs · main.rs (bin `calculator`)
```

The dependency direction is `server → feature → web, store → domain`. A
feature crate never lists another feature crate; only `server` lists features.
The root `Cargo.toml` names each crate's role, and both the Rust tests and
`scripts/ci/archlint.py slices` read it:

```toml
[workspace.metadata.domainforge]
structure = "slices"
domain = ["crates/domain"]
features = ["crates/calculation", "crates/memory"]
composition = ["crates/server"]
domain_allow = []
```

## What to look at

| Where | File | Role |
|---|---|---|
| Domain | `crates/domain/src/calculation.rs` | `perform` and `restore`, both returning `Result<Self, DomainError>`; private fields |
| Domain | `crates/domain/src/register.rs` | A state machine: `Empty` or `Holding(f64)`; `plus` is M+ without I/O |
| Domain | `crates/domain/src/calculation_id.rs` | A UUID's 128 bits; parses and prints, never mints |
| Feature | `crates/calculation/src/app.rs` | The use case; mints a version 7 ID |
| Feature | `crates/calculation/src/app/db.rs` | Every statement of the feature, and `From<sqlx::Error>` that logs the cause |
| Feature | `crates/memory/src/app.rs` | The `CalculationResults` contract this feature owns, and M+ |
| Feature | `crates/memory/src/app/db.rs` | The conditional write that rejects |
| Composition | `crates/server/src/lib.rs` | `connect`, `compose`, `openapi`, and the one route table |
| Composition | `crates/server/src/results.rs` | Keeps the memory contract by calling the calculation service |

## Rust notes

- **A private `app::db` instead of a repository trait.** `app.rs` declares
  `mod db;` without `pub`, so `http` cannot name it: `use crate::app::db;` in
  `http.rs` fails with `error[E0603]: module db is private`. The features
  declare no repository trait because the tests run this SQL on the engine
  the service ships with. A fake store would check no column, bind order,
  constraint, or conditional write.
- **SQLite, the real engine of this reference.** `sqlx` 0.9.1 with
  `default-features = false` and `sqlite`, `runtime-tokio`; `libsqlite3-sys`
  builds SQLite from C, so a C compiler is needed. A service that ships
  PostgreSQL needs PostgreSQL in its CI. This example does not cover
  PostgreSQL's locks, isolation levels, or `FOR UPDATE`.
- **One connection that never expires.** `sqlite::memory:` is a new, empty
  database per connection, so `Db::connect` opens exactly one and turns off
  sqlx's idle timeout (10 minutes) and lifetime (30 minutes). With one
  connection, no statement waits on another feature: M+ finishes its lookup
  before its own first statement.
- **SQL as `&'static str` constants.** `sqlx::query` takes `impl SqlSafeStr`;
  a `format!` string does not compile without `AssertSqlSafe`, which this
  example never uses. No `query!` macro, so no `DATABASE_URL` at build time.
- **Each feature creates its own tables.** `calculation::prepare` and
  `memory::prepare` run `CREATE TABLE IF NOT EXISTS`; memory also inserts its
  one row with `INSERT OR IGNORE`. `server::connect` opens the pool and calls
  both; a second call changes nothing.
- **`restore` re-checks only what the table cannot hold.** A `REAL` column
  stores an infinity, so `Calculation::restore` and `Register::restore` check
  finiteness again; a `CHECK` constraint keeps the operator names. Only
  `app::db` calls them. A stored infinity in the memory row answers 500.
- **The cause is logged where it is dropped.** `From<sqlx::Error>` in each
  `app/db.rs` logs the cause with `tracing::error!` and maps it to the
  feature's `Failed`; no body carries it. `crates/calculation/tests/cause_log.rs`
  runs a statement on a database without the table and checks the `ERROR`
  line names `no such table`.
- **A trait only between features.** The memory feature needs a calculation's
  result. It owns `CalculationResults` (`#[async_trait]`, `Arc<dyn _>`), and
  `server/src/results.rs` implements it with `CalculationService`. A failed
  lookup is `MemoryError::Lookup` and answers 500; it never becomes "no such
  calculation".
- **Concurrency, named in each `app.rs`.** calculation is insert-only. memory
  uses a conditional write that rejects: `UPDATE … WHERE id = 1 AND version
  = ?`; zero rows written answers 409 `memory_changed` and writes nothing. No
  retry: the service has no seam to put a competing write between its read
  and its write.
- **One route table.** Each feature returns its routes as one stateless
  `OpenApiRouter<S>`; `server` merges them once in `route_table()`. The
  router, `/v3/api-docs`, and `openapi()` all come from that table, and
  `openapi()` builds without a database. The handlers read their service with
  `State<Arc<_>>` through `FromRef`, so `compose` supplies the state once.
- **The domain lists no dependencies, dev included.** `DomainError` and
  `CalculationId` implement `Display`, `Error`, and `FromStr` by hand; the
  calculation feature mints the ID with `uuid`. `Register::add` would trip
  Clippy's `should_implement_trait`, so M+ is `Register::plus`.
- **Lints.** `unwrap_used` and `expect_used` are denied outside tests, and
  `allow_attributes_without_reason` is denied everywhere, so every `allow`
  and `expect` attribute states a reason. Test helpers in `tests/` opt out per
  file with a reasoned `#![allow(...)]`.

## HTTP contract

| Request | Answer |
|---|---|
| `POST /api/v1/calculations` `{"operandA","operator","operandB"}` | 201 with the other Rust references' body: `calculationId`, `operandA`, `operator`, `operandB`, `result` |
| `GET /api/v1/calculations/{calculationId}` | 200, the same body |
| `POST /api/v1/memory/additions` `{"calculationId"}` | 200 with the new register: `{"value":4.0}` after one M+ of `8 / 2` |
| `GET /api/v1/memory` | 200 `{"value":null}` while empty |
| `GET /v3/api-docs` | The OpenAPI document |

Errors use the `{"code","message"}` body: 400 `invalid_request` (an array
body, a wrong `Content-Type`, an ID that is not a hyphenated UUID, a path
segment such as `%FF` that is not UTF-8), 404 `calculation_not_found`, 409
`memory_changed`, 422 `calculation_rejected` (also an M+ whose sum is not
finite), and 500 `internal_error`. An unknown path or method keeps axum's
404 or 405.

## Tests

| File | Checks |
|---|---|
| `crates/domain/tests/` | `Calculation::perform` and `restore`, `Register::plus` and `restore`, `CalculationId` parsing |
| `crates/calculation/src/app/db.rs` | A second row with the same ID is refused (private functions) |
| `crates/calculation/tests/` | Keep and read back every column, unknown ID, `prepare` twice, the cause log |
| `crates/memory/src/app/db.rs` | A write from a stale read is refused and changes nothing |
| `crates/memory/src/http.rs` | `MemoryError::Changed` answers 409 `memory_changed` |
| `crates/memory/tests/` | M+ on the real engine; a failing lookup answers 500, not 404 |
| `crates/server/src/lib.rs` | A panic behind `compose`'s layers answers 500 without its message |
| `crates/server/tests/http.rs` | The served contract through `compose` |
| `crates/server/tests/routes.rs` | Every documented operation is routed; the served document is `openapi()` |
| `crates/server/tests/boundaries.rs` | The dependency table, private `app::db`, `sqlx` only in `app/db.rs`, inherited lints, and a planted violation for each check |

There is no end-to-end race test. A test would need a seam that holds one
request between its read and its write, and the reference adds no seam for
tests. The conflict is covered in two places instead: `app/db.rs` writes from
a stale version, and `http.rs` maps the error to 409. Nothing sleeps.

`compose` wires the real lookup, so the two 500 cases use a stand-in for
`CalculationResults`: a failing one through the memory feature's routes
(`crates/memory/tests/collaboration.rs`), and a panicking one through the
private `serve` that `compose` calls, so removing the panic layer from
`compose` fails a test.

## Run

```bash
cd examples/calculator-rust-slices
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p server --bin calculator
```

```bash
curl -X POST http://localhost:8080/api/v1/calculations \
  -H 'Content-Type: application/json' \
  -d '{"operandA": 8, "operator": "DIVIDE", "operandB": 2}'
curl -X POST http://localhost:8080/api/v1/memory/additions \
  -H 'Content-Type: application/json' \
  -d '{"calculationId": "<the calculationId above>"}'
```

The server keeps its data in memory unless `DATABASE_URL` names a file, such
as `sqlite://calculator.db?mode=rwc`. `rust-toolchain.toml` pins Rust 1.100
for `rustup`; a toolchain installed without `rustup` ignores it.

See [examples/README.md](../README.md) for the calculator family and
[`calculator-rust-layered`](../calculator-rust-layered/) for the one-crate
default.

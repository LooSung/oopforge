# Calculator Rust Hexagonal + CQRS Example

CQRS is **not a third architecture** next to layered/hexagonal — it is a
read/write split laid **on top of** one. This example (experimental) shows it on
[`calculator-rust-hexagonal`](../calculator-rust-hexagonal/): the write and read
sides each get their **own ports**.

A Rust port of
[`calculator-kotlin-hexagonal-cqrs`](../calculator-kotlin-hexagonal-cqrs/): same
endpoints, same JSON field names, and the same test intents, with no database
(in-memory store).

- **Command** (`POST /api/v1/calculations`) → `CalculateCommandService` through
  the write port `CalculationRepository`; answers `calculationId` only.
- **Query** (`GET /api/v1/calculations/history?limit=20`,
  `GET /api/v1/calculations/{calculationId}`) → `HistoryQueryService` through the
  read port `HistoryQueryRepository`; answers `HistorySummary` read models and
  never loads the Aggregate.

Both adapters share one `CalculationStore`; the write adapter projects each
calculation into the history read model.

## What to look at

| Side | File | Role |
|---|---|---|
| Domain | `crates/domain/src/calculation.rs` | Aggregate root: `Calculation::perform(...)` |
| Command | `crates/application/src/command/calculate.rs` | Inbound write port (answers `CalculationId`) |
| Command | `crates/application/src/command/calculation_repository.rs` | Outbound write port |
| Command | `crates/application/src/command/calculate_command_service.rs` | Write use case |
| Query | `crates/application/src/query/history_summary.rs` | Read model (projection) |
| Query | `crates/application/src/query/history_query_repository.rs` | Outbound read port |
| Query | `crates/application/src/query/history_query_service.rs` | Read use case (no side effects) |
| Adapter | `crates/adapters/src/persistence/calculation_store.rs` | Shared write model and read projection |
| Adapter | `crates/adapters/src/web/calculator_command_controller.rs` | REST → command |
| Adapter | `crates/adapters/src/web/calculator_query_controller.rs` | REST → query |
| App | `crates/app/src/lib.rs` | Composition root; `main.rs` only serves it |

> Progression: [`*-hexagonal`](../calculator-rust-hexagonal/) (ports and
> adapters) → **this** (hexagonal + CQRS).

## Run

```bash
cd examples/calculator-rust-hexagonal-cqrs
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo run -p app
```

```bash
# command: answers only the id
curl -X POST http://localhost:8080/api/v1/calculations \
  -H 'Content-Type: application/json' \
  -d '{"operandA": 8, "operator": "DIVIDE", "operandB": 2}'

# query: reads the history projection
curl http://localhost:8080/api/v1/calculations/history
```

`rust-toolchain.toml` pins Rust 1.100 for `rustup`; a toolchain installed
without `rustup` ignores it. The OpenAPI document is served at `/v3/api-docs`.

## Checks

- `crates/app/tests/boundaries.rs` (via `cargo test`) fails if `domain` depends
  on anything but `thiserror` and `uuid`, if `application` depends on anything
  but `domain` and those two, if a crate other than `app` depends on `adapters`,
  if `command` and `query` name each other, or if a member skips the workspace
  lints.
- `scripts/ci/archlint.py cqrs` keeps the query side read-only and the command
  side free of read-shaped return types (run from the repository root):

```bash
python3 scripts/ci/archlint.py cqrs \
  examples/calculator-rust-hexagonal-cqrs/crates/application/src
```

## Rust notes

- **The return type carries the split.** `Calculate::handle` answers
  `Result<CalculationId, CalculateError>`. `archlint.py cqrs` rejects a command
  service function that returns a `*Summary` or `*Response`.
- **Two sides, one crate.** `command` and `query` are modules of `application`,
  so the compiler does not keep them apart; `boundaries.rs` scans the sources
  instead. `PortError` sits beside them, owned by neither.
- **Aggregate with private fields.** `Calculation::perform(...)` is the only way
  in and returns `Result<Self, DomainError>`. Getters are by value; there are no
  setters.
- **Finite in, finite out.** `perform` rejects a non-finite operand as well as a
  non-finite result, because `1 / inf` is a finite `0.0`. Both answer `422`,
  though no JSON body can spell a non-finite number.
- **An ID is opaque.** `CalculationId` has no accessor: `Display` writes it
  across a boundary and `FromStr` reads it back.
- **A positive limit is a type.** The read ports take `NonZeroUsize`, so `0`, a
  negative number, and text fail while the query string is parsed, and no use
  case checks the value.
- **Time is formatted at the edge.** `domain` keeps `std::time::SystemTime`; the
  web adapter prints it with `jiff` (in `adapters` only, `std` feature) as UTC
  with three fraction digits, truncated.
- **Errors are values.** `DomainError` (`thiserror`) becomes
  `CalculateError::Rejected` → `422 calculation_rejected`; a `PortError` from
  either side answers `500 internal_error` and logs its cause.
- **Synchronous `Send + Sync` ports held as `Arc<dyn _>`.** The in-memory
  adapters never await, and an `async fn` in a trait is not dyn-compatible
  (probe P8 in `docs/verification/rust-axum-stack-2026-12-14.md`). A database
  adapter needs async ports, through `async-trait` or a generic with an
  explicit `Send` future.
- **Locks never panic.** Every `Mutex` is read with
  `lock().unwrap_or_else(PoisonError::into_inner)`; `unwrap_used` and
  `expect_used` are denied outside tests by `[workspace.lints.clippy]`, which
  every member inherits with `lints.workspace = true`.
- **Test helpers opt out per file.** `clippy.toml` allows `unwrap` and `expect`
  in `#[test]` bodies. Helper functions in a member's `tests/` still trip the
  lints, so those files start with an `#![allow(...)]` for them.
- **Panics answer 500.** `CatchPanicLayer::custom` returns the `internal_error`
  body. The default panic hook still prints the panic message to stderr.
- **Logging is installed in `main`.** Without a subscriber every `tracing` event
  is dropped.

### Differences from the Kotlin reference

Kotlin CQRS has no error handler, so Spring answers its own error body. The
Kotlin column was observed on that example's jar (JDK 21, Spring Boot 3.5.14);
the Rust column keeps the error contract of the plain hexagonal example.

| Request or field | Kotlin | Rust |
|---|---|---|
| Division by zero | 500 | 422 `calculation_rejected` |
| Result overflow (`1e308 * 10`) | 201, history shows `"result":"Infinity"` | 422 `calculation_rejected` |
| Missing or `null` operand | 201, stored as `0.0` | 400 `invalid_request` |
| Numeric string `"8"`, numeric operator `0`, text after the closing brace | 201 | 400 `invalid_request` |
| Missing `operator`, array body, malformed JSON | 400, Spring body | 400 `invalid_request` |
| No `Content-Type`, or `text/plain` | 415 | 400 `invalid_request` |
| 3 MiB body | 201 | 400 `invalid_request` (axum's 2 MiB default) |
| ID that is not a UUID | 500 | 400 `invalid_request` |
| `limit=0`, `limit=-1` | 500 | 400 `invalid_request` |
| `limit=abc` | 400, Spring body | 400 `invalid_request` |
| `limit=` (empty) | 200, the default 20 | 400 `invalid_request` |
| Unknown path or method | 404 or 405, Spring body | 404 or 405, empty body |
| `performedAt` | 0, 3, 6, or 9 fraction digits, following the value (six here) | always three |
| Large and small numbers | `1.0E22`, `1.0E-7` | `1e+22`, `1e-7` |
| `/v3/api-docs` | 404 | OpenAPI document |
| New IDs | UUID version 4 | version 7, sorted by creation time |

The same as Kotlin: the success bodies and their key order, 404 with an empty
body for an unknown ID, an upper-case ID finds the record, a duplicate key keeps
the last value, unknown fields are ignored, `-0.0` stays `-0.0`, and `limit`
defaults to 20.

Kotlin's `CalculateCommandServiceTest` and `HistoryQueryServiceTest` use the real
in-memory adapters. The `application` crate cannot depend on `adapters`, so both
live in `crates/adapters/tests/`.

See [examples/README.md](../README.md) for the calculator family.

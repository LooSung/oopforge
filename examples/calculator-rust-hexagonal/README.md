# Calculator Rust Hexagonal Example

Minimal **Axum + hexagonal** reference for DomainForge in Rust (experimental): the
`calculate` use case via ports and adapters, with no database (in-memory
repository).

A Rust port of [`calculator-kotlin-hexagonal`](../calculator-kotlin-hexagonal/):
same HTTP contract, same JSON field names, and the same test intents. A cargo
workspace with one crate per hexagon ring, so the compiler and
`crates/app/tests/boundaries.rs` enforce the dependency direction.

## What to look at

| Layer | File | Role |
|---|---|---|
| Domain | `crates/domain/src/calculation.rs` | Aggregate root: `Calculation::perform(...)` |
| Domain | `crates/domain/src/operator.rs` | Enum whose `apply` matches on itself |
| Domain | `crates/domain/src/calculation_performed.rs` | Domain event |
| Application | `crates/application/src/required/calculation_repository.rs` | Outbound port |
| Application | `crates/application/src/service/calculate_service.rs` | Use case, called by the web adapter directly |
| Application | `crates/application/src/service/calculate_command.rs` | Use case input, result, and error |
| Adapter | `crates/adapters/src/web/calculator_controller.rs` | REST → use case |
| Adapter | `crates/adapters/src/persistence/in_memory_transactional_adapter.rs` | Atomic repository + outbox |
| Adapter | `crates/adapters/src/messaging/outbox_relay.rs` | At-least-once external delivery |
| App | `crates/app/src/lib.rs` | Composition root; `main.rs` only serves it |

The `domain` crate depends on `thiserror` and `uuid` only, and `application` on
`domain` plus those two; `boundaries.rs` fails otherwise, and an import of a
crate that is not a dependency does not compile.

The calculate use case takes the Aggregate's events and dispatches them; the
handler maps `CalculationPerformed` to a `CalculationPerformedV1` outbox message.
The repository's `save(calculation, messages)` then stores both in one commit.
The relay runs after commit; its consumer deduplicates by outbox message ID.

The web adapter validates requests, maps failures to safe JSON, replays matching
`Idempotency-Key` requests, rejects key conflicts, echoes `X-Correlation-Id`,
and records a secret-free audit entry. Idempotency, audit, repository, and
outbox stores are in-memory reference adapters, not multi-instance production
storage. The OpenAPI document is served at `/v3/api-docs`.

## Run

```bash
cd examples/calculator-rust-hexagonal
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo run -p app
```

```bash
curl -X POST http://localhost:8080/calculations \
  -H 'Content-Type: application/json' \
  -d '{"operandA": 8, "operator": "DIVIDE", "operandB": 2}'
```

`rust-toolchain.toml` pins Rust 1.100 for `rustup`; a toolchain installed
without `rustup` ignores it.

## Rust notes

- **Aggregate with private fields.** `Calculation` has no public constructor
  and no `Default`; `Calculation::perform(...)` is the only way in and returns
  `Result<Self, DomainError>`. Getters are by value; there are no setters.
  It rejects a non-finite operand or result, so no caller can build one that
  JSON would print as `null`.
- **Events are taken once.** `take_events(&mut self)` uses `std::mem::take`, so a
  second call returns an empty `Vec`. The service takes and dispatches them
  before `save` moves the Aggregate into the repository, so the stored
  Aggregate never carries events that were not dispatched. Kotlin saves first,
  then dispatches inside its transaction; here dispatch comes first, because
  the transaction lives only inside `save`.
- **An event enum replaces `eventType()`.** `DomainEvent` is an enum; the
  dispatcher `match`es it and routes each variant to its typed handlers, so a
  new event does not compile until it is routed.
- **Errors are values.** `DomainError` (`thiserror`) becomes
  `CalculateError::Rejected` → `422 calculation_rejected`; any `PortError`
  becomes `CalculateError::Failed` → `500 internal_error`. Kotlin's
  `require`/`check` split becomes these two variants. The `PortError` cause is
  logged at `error`, inside the request's correlation span; the body never
  carries it. Kotlin logs a fixed message only.
- **No inbound port.** Kotlin's `provided/Calculate` interface has one
  implementation, so the web adapter holds `Arc<CalculateService>` and calls
  its `handle` directly. The 500 tests in
  `crates/adapters/tests/unexpected_failure_web.rs` wire the real service to
  a repository that fails or panics, instead of a stand-in service.
- **Synchronous `Send + Sync` ports held as `Arc<dyn _>`.** The in-memory
  adapters never await, and an `async fn` in a trait is not dyn-compatible
  (probe P8 in `docs/verification/rust-axum-stack-2026-12-14.md`). A database
  adapter makes its ports async with `#[async_trait]` and keeps them
  `Arc<dyn _>` (`skills/lang/rust-axum-ports.md`).
- **The adapter owns the transaction.** Kotlin's in-memory adapter keeps
  the open transaction in a `ThreadLocal`. An async task can resume on another
  thread after an `.await`, so a thread-keyed transaction fails there (the
  probe in `docs/verification/rust-axum-async-ports-2026-12-16.md`). Here one
  port call, `CalculationRepository::save(calculation, outbox)`, writes the
  Aggregate and its outbox messages under one lock; a database adapter opens
  and commits its transaction inside that call. Handlers run before `save`, outside
  it: they only map an event to messages and write nothing, so a handler's
  `Err` or panic leaves nothing stored.
- **The integration event version is part of the type.**
  `CalculationPerformedV1::new` takes no version, so Kotlin's
  `init { require(...) }` has nothing to check.
- **Locks never panic.** Every `Mutex` is read with
  `lock().unwrap_or_else(PoisonError::into_inner)`; `unwrap_used` and
  `expect_used` are denied outside tests by `[workspace.lints.clippy]`, which
  every member inherits with `lints.workspace = true`.
- **Test helpers opt out per file.** `clippy.toml` allows `unwrap` and `expect`
  in `#[test]` bodies. Helper functions in a member's `tests/` still trip the
  lints, so those files start with
  `#![allow(clippy::unwrap_used, clippy::expect_used)]`.
- **Reflection becomes a pattern.** The audit check that the entry holds only
  `correlationId`, `action`, and `outcome` is an exhaustive destructuring in a
  unit test beside `AuditEntry`: a new field stops it compiling.
- **Panics answer 500.** `CatchPanicLayer::custom` returns the `internal_error`
  body, and the correlation and audit middleware is the outermost layer, so the
  500 keeps its `X-Correlation-Id` and is audited as `failed`. The default
  panic hook still prints the panic message to stderr.
- **Logging is installed in `main`.** `tracing_subscriber::fmt().init()` runs
  before anything logs; without a subscriber every `tracing` event is dropped.
  The request span carries the correlation ID, as Kotlin's MDC does.

### Differences from the Kotlin reference

Deliberate, each covered by `crates/app/tests/request_contract.rs`:

| Request | Kotlin | Rust |
|---|---|---|
| No `Content-Type` or `text/plain` | 500 | 400 `invalid_request` |
| Body over axum's 2 MiB default | not run | 400 `invalid_request` |
| Unknown path or method | 500 | axum's 404 or 405, empty body |
| Numeric string `"8"`, numeric operator `0`, text after the closing brace | 201 | 400 `invalid_request` |
| Result overflow (`1e308 * 10`) | 201, `"result":"Infinity"` | 422 `calculation_rejected` (a domain rule) |
| `Idempotency-Key` with non-ASCII bytes | not run | 400 `invalid_request` |

The same as Kotlin: an array body is 400, a duplicate key keeps the last value,
unknown fields are ignored, and `-0.0` is answered and compared as `0.0`.
Large and small numbers differ in text only: `1e10` is `10000000000.0`, not
`1.0E10`. The response is otherwise byte-for-byte the Kotlin key order and
format (`8` is `8.0`).

The service tests that use the real in-memory adapter live in
`crates/adapters/tests/transactional_calculation.rs`, because the `application`
crate cannot depend on `adapters`.

See [examples/README.md](../README.md) for the calculator family.

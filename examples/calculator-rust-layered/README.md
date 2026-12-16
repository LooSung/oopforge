# Calculator Rust Layered Example

Minimal **Axum 3-tier (layered)** reference for DomainForge in Rust
(experimental): the `calculate` use case across
`controller / service / repository / domain`, no database (in-memory). One
crate, one module folder per layer.

A Rust port of [`calculator-kotlin-layered`](../calculator-kotlin-layered/):
same route, same JSON field names, and the same test intents, with the error
bodies and number format of
[`calculator-rust-hexagonal`](../calculator-rust-hexagonal/). Layered is for
small services, so it has no ports crate, events, outbox, idempotency,
correlation ID, or audit; see the hexagonal example for those.

Each layer is its **own folder** (the current layer-layout Hard Rule), and the
controller goes through the service, never straight to the repository.

## Layout

```text
src/
├── controller/   calculator_controller · router · request, response, error types
├── service/      calculator_service (CalculateCommand, CalculationResult)
├── repository/   calculation_repository (trait) · in_memory_calculation_repository
├── domain/       calculation (aggregate) · operator · calculation_id · domain_error
├── lib.rs        composition root
└── main.rs       logging, listener, shutdown
```

`src/controller.rs` and its three siblings are the module roots of those
folders.

## Run

```bash
cd examples/calculator-rust-layered
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run
```

- OpenAPI: http://localhost:8080/v3/api-docs

```bash
curl -X POST http://localhost:8080/api/v1/calculations \
  -H 'Content-Type: application/json' \
  -d '{"operandA": 6, "operator": "MULTIPLY", "operandB": 7}'
```

The layer rules can also be checked without cargo, from the repository root:

```bash
python3 scripts/ci/archlint.py layered examples/calculator-rust-layered/src
```

`rust-toolchain.toml` pins Rust 1.100 for `rustup`; a toolchain installed
without `rustup` ignores it.

## Rust notes

- **The compiler does not enforce the layers.** Inside one crate any module can
  name any other with `crate::`. `tests/architecture.rs` scans the sources for
  upward references and for framework crates in `domain/`, and `archlint.py`
  checks the folder layout and that the controller does not name the repository
  module.
- **Flat layer folders.** The request and response types sit directly in
  `controller/`, not in a `dto/` subfolder: `archlint.py` reads a file's layer
  from the folder that holds it.
- **Aggregate with private fields.** `Calculation::perform(...)` is the only way
  in and returns `Result<Self, DomainError>`. It refuses a non-finite operand as
  well as a non-finite result. Getters are by value; there are no setters.
  `CalculationId` wraps a private `Uuid` and crosses boundaries through
  `Display`.
- **Synchronous `Send + Sync` repository held as `Arc<dyn _>`.** The in-memory
  store never awaits, and `save` cannot fail, as in Kotlin. A database
  repository would be async and return a `Result`.
- **Locks never panic.** The `Mutex` is read with
  `lock().unwrap_or_else(PoisonError::into_inner)`; `[lints.clippy]` denies
  `unwrap_used` and `expect_used`, and `clippy.toml` allows both in tests.
- **Panics answer 500.** `CatchPanicLayer::custom` returns the `internal_error`
  body without the panic message. The default panic hook still prints it to
  stderr.
- **Logging is installed in `main`.** Without a subscriber every `tracing` event
  is dropped.

### Differences from the Kotlin reference

These are deliberate, including 422 for division by zero and `0.0` for a `-0.0`
operand, as in the hexagonal reference.

The Kotlin layered example has no exception handler, so its errors are Spring
Boot's defaults. Here the 400, 422, and 500 answers carry a
`{"code": ..., "message": ...}` body: `invalid_request`,
`calculation_rejected`, or `internal_error`. An unknown path or method answers
404 or 405 in both, as each framework does it.

| Request | Kotlin | Rust |
|---|---|---|
| Division by zero | 500 | 422 |
| Result overflow (`1e308 * 10`) | 201, `"result":"Infinity"` | 422 (a domain rule) |
| Numeric string `"8"`, numeric operator `0`, text after the closing brace | 201 | 400 |
| `Content-Type: text/plain` | 415 | 400 |
| `-0.0` operand | answered as `-0.0` | answered as `0.0` |

There is also no Swagger UI; only the OpenAPI document is served. `CalculationId`
has no counterpart to Kotlin's `of(raw)`, because nothing parses an ID.

See [examples/README.md](../README.md) for the calculator family.

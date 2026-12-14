---
name: rust-axum
description: Express the OOPforge Hard Rules in a Rust Axum backend — crate or module boundaries, private fields behind a Result factory, newtype IDs, enums with behaviour, one error-to-HTTP contract, dyn-compatible ports, and the Axum traps the probes found.
tags: [rust, axum, domain, validation]
stability: experimental
---

# Rust Axum

## When to use

Use this with `skeleton/backend-skeleton.md` for a `rust-axum-*` stack. The
stack is **experimental**: the references, `archlint.py`, the domain review,
the cargo boundary tests, and Clippy cover it, but it sits outside the 1.x
compatibility promise. Enforcement is in `skeleton/lint-enforcement-rust.md`.

## Toolchain

| Piece | References use | Why |
|---|---|---|
| Rust | 1.100, edition 2024, `resolver = "3"` | `rust-toolchain.toml` pins it for `rustup`; a toolchain installed without `rustup` ignores the file |
| `axum` | 0.8, feature `macros` | `#[derive(FromRequest)]` for the rejection mapping |
| `tokio` | ≥ 1.54.2 | RUSTSEC-2026-0384 affects only the yanked 1.54.0 |
| `tower`, `tower-http` | 0.5 (tests), 0.7 with `catch-panic` | `ServiceExt::oneshot`; the panic layer |
| `serde`, `serde_json` | 1, `serde_json` ≥ 1.0.157 | adapters only; 1.0.157 fixes RUSTSEC-2026-0649 and -0650 |
| `thiserror`, `uuid` | 2, 1 with `v7` | the only domain dependencies |
| `tracing`, `tracing-subscriber` | 0.1, 0.3 | global subscriber in `main` only |
| `utoipa`, `utoipa-axum` | 6, 0.3 | resolve with one axum 0.8.9 |
| `jiff` | 1, `default-features = false`, `std` | timestamps, in adapters only |

- A real database: `sqlx` 0.9 needs Rust 1.94 or later. The references keep
  every store in memory and do not run it.
- No `chrono`: RUSTSEC-2026-0543 marks it unmaintained. The domain keeps
  `std::time::SystemTime`; the web adapter formats it with `jiff`.
- No validator crate: the serde types are the validation (Boundaries below).
- The references read no `.env` file. `dotenv` carries RUSTSEC-2021-0141;
  `dotenvy` has no RustSec advisory as of 2026-12-14.
- These advisory and MSRV facts were checked on 2026-12-14 against crates.io
  and rustsec/advisory-db; the stack's verification record lists them.

## Layout

- **Layered** (`rust-axum-layered`): one crate, one folder per layer —
  `src/controller/`, `service/`, `repository/`, `domain/` — each with a
  sibling module root (`src/controller.rs`). archlint also accepts a `mod.rs`,
  but the copied `tests/architecture.rs` reads `src/<layer>.rs`. Keep each
  layer folder flat: request and response types sit directly in `controller/`.
- **Hexagonal** (`rust-axum-hexagonal`): a workspace with
  `members = ["crates/*"]` and the crates `domain`, `application`, `adapters`,
  `app`. `domain` depends on `thiserror` and `uuid` only, `application` on
  `domain` plus those two, and only `app` on `adapters`.
- **CQRS**: `application/src/command/` and `query/`, with `PortError` beside
  them, owned by neither.
- Snake-case role names: `calculator_controller.rs`,
  `calculation_repository.rs`, `calculate_command_service.rs`,
  `history_query_service.rs`. archlint reads the role from them.
- HTTP tests in `tests/` send requests to the composed `Router` with
  `tower::ServiceExt::oneshot`; no port is bound.

## Hard Rules in Rust

| Hard Rule | Rust form | Checked by |
|---|---|---|
| Domain framework imports: 0 | hexagonal: `domain` lists `thiserror` and `uuid` only, so another crate does not compile; layered: no `axum`, `serde`, `tokio`, `tower`, `tracing`, `utoipa` path in `domain/` | boundary test (hexagonal), `tests/architecture.rs` (layered), domain review |
| No public setters | private fields on every domain struct — Aggregate, value object, event — getters by value; a state change is a `&mut self` method with a domain name | domain review (`pub` fields on any struct in `domain/`) |
| Factory guards invariants | no public constructor and no `Default`: `Calculation::perform(..) -> Result<Self, DomainError>` | code review |
| Boundary collections are copied | lend `&[T]`, hand over once with `std::mem::take` (`take_events`, `#[must_use]`), or return an owned clone; never a `pub` `Vec` or `&mut Vec` | code review |
| Other Aggregates by ID | `pub struct CalculationId(Uuid)` with a private field; `Display` out, `FromStr` in, `Uuid::now_v7()` | domain review (`pub` tuple field) |
| Intent in types | an `enum` with behaviour (`Operator::apply` matches on `self`); `DomainEvent` is an enum, so a new event does not compile until routed; `NonZeroUsize` for a positive limit | code review |

The 20-line rule covers every Rust `fn` body. `unwrap` and `expect` are denied
outside tests by Cargo `[lints.clippy]` (layered) or `[workspace.lints.clippy]`
(hexagonal); read a `Mutex` with `lock().unwrap_or_else(PoisonError::into_inner)`.

## Errors to HTTP

| Failure | Path | Answer |
|---|---|---|
| Domain rule | `DomainError` (`thiserror`) → `CalculateError::Rejected` via `#[from]` and `?` | 422 `calculation_rejected` |
| Port | `PortError(Box<dyn Error + Send + Sync>)` → `CalculateError::Failed` | 500 `internal_error`; the cause is logged with `tracing::error!`, never sent |
| Unreadable request | every `JsonRejection` and `QueryRejection` → `ApiError::InvalidRequest` (`impl From`); a path segment that does not parse, in its extractor | 400 `invalid_request` |
| Panic | `CatchPanicLayer::custom(handler)` returns the same `ApiError` body | 500 `internal_error` |

Every error body is `{"code": ..., "message": ...}` from one `ApiError` enum
that implements `IntoResponse`.

## Ports and wiring

- A port is a `Send + Sync` trait in `application` (layered: `repository/`),
  held as `Arc<dyn Port>`. The in-memory references use synchronous ports,
  because nothing awaits.
- Real async I/O behind `dyn` needs `#[async_trait]` on the port, in
  `application`, never `domain`. A generic port that declares
  `-> impl Future<Output = _> + Send` also works, by static dispatch only.
- Keep a port dyn-compatible: no generic methods. A transaction takes
  `Box<dyn FnOnce() -> Result<(), PortError> + 'a>`, not a generic `run<T>`.
- The composition root is a library function — `app()`,
  `CalculatorApp::compose()`, `compose()` — so `tests/` build the wiring that
  `main` serves. `main` installs the subscriber, binds, and runs
  `axum::serve(..).with_graceful_shutdown(..)`.
- Router state is the `Arc` the handlers need. With two ports, give each
  sub-router its own `with_state` and `merge` them (the CQRS reference).
- axum 0.8 extractors implement `FromRequestParts` with a plain `async fn`.
  `Option<E>` needs `OptionalFromRequestParts` (the `Idempotency-Key`
  extractor).

## Boundaries

- Request types derive `Deserialize` and `ToSchema` with
  `rename_all = "camelCase"` and plain `f64` and enum fields: serde rejects an
  absent or `null` field itself, so no `Option` and no validator. A `From`
  impl maps the request enum to the domain enum; serde stays out of `domain`.
- Read the body as an object first: `JsonObject(Map<String, Value>)` derives
  `Deserialize` with `#[serde(transparent)]` and `FromRequest` with
  `#[from_request(via(Json), rejection(ApiError))]`; then
  `serde_json::from_value` into the request type.
- Query strings and path segments get the same mapping (the CQRS reference):
  `HistoryParams` derives `FromRequestParts` with
  `#[from_request(via(Query), rejection(ApiError))]`, and `CalculationIdPath`
  implements `FromRequestParts` over `Path<String>` and the ID's `FromStr`. A
  bad `limit` or a non-UUID ID is 400 `invalid_request`.
- OpenAPI: `OpenApiRouter::<S>::with_openapi(ApiDoc::openapi())
  .routes(routes!(handler)).split_for_parts()`, then a plain
  `.route("/v3/api-docs", ..)` returning `Json(api)`; the references bundle no
  Swagger UI. With the object-first extractor, write
  `request_body = CalculateRequest` in `#[utoipa::path]`.
- Correlation IDs that must cover a rejected body, 404, and 405 are
  `axum::middleware::from_fn` middleware, not an extractor: a handler never
  runs for a malformed body.

## Traps

- **`Json<T>` rejections are not one 400.** Verified: axum 0.8.9 answers 400
  for malformed JSON, 422 for a missing, `null`, or mistyped field, 415 for a
  missing or wrong `Content-Type`, and 413 for a 3 MiB body (the default limit
  is 2 MiB), each as `text/plain` quoting serde's detail. Map every
  `JsonRejection`.
- **A derived struct accepts an array.** Verified: `[2,"ADD",3]` deserializes
  into the request struct; the object-first read answers 400 and keeps the
  last of two duplicate keys.
- **`/:id` panics.** Verified: axum 0.8 refuses `/:id` and `/*rest` at
  registration; write `/{id}` and `/{*rest}`.
- **Native `async fn` ports are not `dyn`.** Verified: on Rust 1.100 an
  `async fn` in a trait held as `Arc<dyn _>` fails with `E0038`; the same
  port with `#[async_trait]` builds and answers 200 in a handler.
- **A member without `lints.workspace = true` is silent.** Verified: Clippy
  reports nothing in it, prints only `cargo::missing_lints_inheritance`, and
  `-D warnings` still exits 0. `#![deny(..)]` in `lib.rs` is silent in
  `tests/`.
- **`tests/` helpers in a workspace member trip the lints.** Verified: with
  `clippy.toml`'s `allow-unwrap-in-tests`, a non-`#[test]` helper in a
  member's `tests/` still fails `unwrap_used`; start that file with
  `#![allow(clippy::unwrap_used, clippy::expect_used)]`.
- **`tracing` without a subscriber prints nothing.** Verified: an `error!`
  before `tracing_subscriber::fmt().init()` is lost. Call `init()` in `main`
  only; a test that reads logs scopes one with
  `tracing::subscriber::set_default`.
- **The panic layer's place decides the headers.** Verified: middleware added
  before `CatchPanicLayer` (inside it) loses its header on the 500. The last
  `.layer` is the outermost.
- **A non-finite `f64` is `null`.** Verified: serde_json writes an
  overflowing result as `null`; the references' domain rejects a non-finite
  operand or result instead.

## What the checks cannot see

- archlint reads a layer from a file's own folder: a role-named file in a
  subfolder (`controller/http/order_controller.rs`) is `L1 misplaced`, and a
  file without a role name there escapes `L2`. `tests/architecture.rs` still
  reads subfolders.
- The layered framework lists are deny-lists. `tests/architecture.rs` names
  only the crates the layered reference uses, and the review does not know
  `jiff`: add every crate the project brings in. The hexagonal allow-list has
  no such gap.
- `tests/architecture.rs` drops only text after `//`; the CQRS
  `boundaries.rs` looks for the bare word `command` or `query`, so a local
  variable named `query` on the command side fails it.
- archlint `C1` matches names: `HashMap::insert` in a query service is
  reported; a mutation under another name is not.
- Collection copies, factories without `Default`, and where `#[async_trait]`
  sits are code-review items.

## Prohibited

- `axum`, `serde`, `tokio`, `tower`, `tracing`, `utoipa`, `sqlx`, or
  `async-trait` in the domain, as a dependency or a path.
- `pub` fields on any domain struct; a public constructor or `Default` on an
  Aggregate; setters.
- `unwrap` or `expect` outside tests; lints as crate attributes instead of
  Cargo `[lints]`.
- `chrono`; business logic in a handler, extractor, or middleware.

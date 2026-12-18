---
name: rust-axum
description: Express the DomainForge Hard Rules in a Rust Axum backend — layered by default, crate or module boundaries, Java/OOP terms in their Rust form, private domain fields behind a Result factory, newtype IDs, enums with behaviour, and one error-to-HTTP contract. Ports and wiring are in lang/rust-axum-ports.md; the Axum traps and check blind spots are in lang/rust-axum-traps.md.
tags: [rust, axum, domain, validation]
stability: experimental
---

# Rust Axum

## When to use

Use this with `skeleton/backend-skeleton.md` for a `rust-axum-*` stack. The
stack is **experimental**: the references, `archlint.py`, the domain review,
the cargo boundary tests, and Clippy cover it, but it sits outside the 2.x
compatibility promise. Enforcement is in `skeleton/lint-enforcement-rust.md`;
ports and wiring are in `lang/rust-axum-ports.md`; the Axum traps and what the
checks cannot see are in `lang/rust-axum-traps.md`; slices in `lang/rust-axum-slices.md`.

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

- A real database: `sqlx` 0.9 needs Rust 1.94 or later. The layered and hexagonal
  references keep every store in memory; the slices reference runs `sqlx` 0.9 on SQLite.
- No `chrono`: RUSTSEC-2026-0543 marks it unmaintained. The domain keeps
  `std::time::SystemTime`; the web adapter formats it with `jiff`.
- No validator crate: the serde types are the validation (Boundaries below).
- The references read no `.env` file. `dotenv` carries RUSTSEC-2021-0141;
  `dotenvy` has no RustSec advisory as of 2026-12-14.
- These advisory and MSRV facts were checked on 2026-12-14 against crates.io
  and rustsec/advisory-db; the stack's verification record lists them.

## Default structure

Once the user has chosen Rust Axum, recommend one structure; the user
confirms the stack before Skeleton:

- `rust-axum-layered` — the default for a small service: one feature, one
  or two people.
- `rust-axum-slices` — when the service has two or more features (bounded
  contexts), or several people or agents change it in parallel: one crate
  per feature, so cargo refuses a feature that names another
  (`lang/rust-axum-slices.md`).
- `rust-axum-hexagonal` — only when a port has two or more outbound
  adapters that both ship, such as a `sqlx` store and an in-memory store
  both selectable in the composition root. A test fake alone does not
  count: layered already takes fakes through `Arc<dyn Port>`.

The CQRS variant stays the CQRS choice on top of hexagonal (`oop/cqrs.md`).
One crate keeps the build and the wiring simple; a workspace buys
compiler-enforced boundaries. This default is for choosing a new project's
stack; a review does not report an existing workspace for it.

## Layout

- **Layered** (`rust-axum-layered`): one crate, one folder per layer —
  `src/controller/`, `service/`, `repository/`, `domain/` — each with a
  sibling module root (`src/controller.rs`). archlint also accepts a `mod.rs`,
  but the copied `tests/architecture.rs` reads `src/<layer>.rs`. Keep each
  layer folder flat: request and response types sit directly in `controller/`.
- **Hexagonal** (`rust-axum-hexagonal`): a workspace with
  `members = ["crates/*"]` and the crates `domain`, `application`, `adapters`,
  `app`. `domain` depends on `thiserror` and `uuid` only, `application` on
  `domain` plus those two (and `async-trait` once a port is async,
  `lang/rust-axum-ports.md`), and only `app` on `adapters`.
- **CQRS**: `application/src/command/` and `query/`, with `PortError` beside
  them, owned by neither.
- **Slices** (`rust-axum-slices`): one crate per feature (`lang/rust-axum-slices.md`).
- Snake-case role names: `calculator_controller.rs`,
  `calculation_repository.rs`, `calculate_command_service.rs`,
  `history_query_service.rs`. archlint reads the role from them.
- HTTP tests in `tests/` send requests to the composed `Router` with
  `tower::ServiceExt::oneshot`; no port is bound.

## OOP terms in Rust

"OOP" here means encapsulation and invariants — private fields, a factory
that guards the invariants, behaviour on the type — not inheritance or class
hierarchies.

| Java/OOP term | Rust form |
|---|---|
| class | `struct` + `impl` |
| interface | `trait`, only at a port or for a real second implementation |
| abstract class, inheritance | composition; a trait with default methods only when real implementations share them |
| `@Transactional` | the adapter owns the transaction, or an explicit `Tx` value (`lang/rust-axum-ports.md`) |
| polymorphism over a closed set | `enum` + exhaustive `match` |
| polymorphism over an open set | trait object (`Arc<dyn Trait>`, a dyn-compatible trait) |
| `private` field + getter | private field; a getter returns a `Copy` value, or lends `&T`, `&str`, `&[T]` |
| static factory | associated `fn` returning `Result<Self, DomainError>` |
| `null` | `Option<T>` |
| checked exception | `Result` + a `thiserror` enum |
| package-private | `pub(super)` from a child module, or `pub(in crate::<module>)`; a `pub use` re-export is deliberate API exposure |

## Hard Rules in Rust

| Hard Rule | Rust form | Checked by |
|---|---|---|
| Domain framework imports: 0 | hexagonal: `domain` lists `thiserror` and `uuid` only, so another crate does not compile; layered: no `axum`, `serde`, `tokio`, `tower`, `tracing`, `utoipa` path in `domain/` | boundary test (hexagonal), `tests/architecture.rs` (layered), domain review |
| No public setters | private fields on every domain struct — Aggregate, value object, event — getters by value; a state change is a `&mut self` method with a domain name | domain review (`pub` fields on any struct in `domain/`; `pub(crate)` too in layered) |
| Factory guards invariants | no public constructor and no `Default`: `Calculation::perform(..) -> Result<Self, DomainError>` | code review |
| Boundary collections are copied | lend `&[T]`, hand over once with `std::mem::take` (`take_events`, `#[must_use]`), or return an owned clone; never a `pub` `Vec` or `&mut Vec` | code review |
| Other Aggregates by ID | `pub struct CalculationId(Uuid)` with a private field; `Display` out, `FromStr` in, `Uuid::now_v7()` | domain review (`pub` tuple field) |
| Intent in types | an `enum` with behaviour (`Operator::apply` matches on `self`); `DomainEvent` is an enum, so a new event does not compile until routed; `NonZeroUsize` for a positive limit; a state machine is an enum whose variants carry that state's data; a transition is a function without I/O | code review |

`rust-axum-slices` changes three of these forms — what the domain crate may
depend on, which structs keep every field private, and where an ID is minted
(`lang/rust-axum-slices.md`).

The 20-line rule covers every Rust `fn` body except a match table (one `match`,
one or two lines per arm) and ported code kept line for line with its baseline.
Cargo lints deny `unwrap` and `expect` outside tests; one item may carry a reasoned
`#[expect(clippy::expect_used, reason = "...")]`. Clippy refuses it without a reason
only where `allow_attributes_without_reason = "deny"` is set (the slices reference and its template);
otherwise a reviewer checks it. Read a `Mutex` with `lock().unwrap_or_else(PoisonError::into_inner)`.

## Layered encapsulation

In `rust-axum-layered` the domain is one module in the same crate as
`controller/`, `service/`, and `repository/`, so a field whose visibility
reaches the crate root — `pub(crate)`, `pub(in crate)`, or a `super` path
that climbs out of `domain` — lets the service and the controller read and
write it.

- Domain struct fields are private. `pub(super)` in a file under `domain/`
  and `pub(in crate::domain)` stay inside the domain module
  (`Operator::apply` in the reference). In `domain.rs` or `domain/mod.rs`
  itself `super` is the crate root, so `pub(super)` there is crate-wide.
- Domain submodules stay private, and `domain.rs` re-exports the types with
  `pub use` (`examples/calculator-rust-layered/src/domain.rs`).
- The domain review reports such a field in a layered domain as
  `PUBLIC_MUTABLE_DOMAIN_FIELD` (`skeleton/lint-enforcement-rust.md`).

In hexagonal the domain is its own crate, so `pub(crate)` stays inside it.

## Errors to HTTP

| Failure | Path | Answer |
|---|---|---|
| Domain rule | `DomainError` (`thiserror`) → `CalculateError::Rejected` via `#[from]` and `?` | 422 `calculation_rejected` (the references' choice; the project's error contract decides the code) |
| Port | `PortError(Box<dyn Error + Send + Sync>)` → `CalculateError::Failed` | 500 `internal_error`; the cause is logged with `tracing::error!`, never sent |
| Unreadable request | every `JsonRejection` and `QueryRejection` → `ApiError::InvalidRequest` (`impl From`); a path segment that does not parse, in its extractor | 400 `invalid_request` |
| Panic | `CatchPanicLayer::custom(handler)` returns the same `ApiError` body | 500 `internal_error` |

Every error body is `{"code": ..., "message": ...}` from one `ApiError` enum
that implements `IntoResponse`.

## Ports and wiring

Ports, async I/O, transactions, the inbound port, and the composition root
are in `lang/rust-axum-ports.md`.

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

The Axum traps the probes found and what the checks cannot see: `lang/rust-axum-traps.md`.

## Prohibited

- `axum`, `serde`, `tokio`, `tower`, `tracing`, `utoipa`, `sqlx`, or
  `async-trait` in the domain, as a dependency or a path.
- `pub` fields on any domain struct, and crate-wide fields (`pub(crate)`)
  in a layered domain; a public constructor or `Default` on an
  Aggregate; setters.
- `unwrap` outside tests, or an `expect` there without an item-level `#[expect]`
  that gives a `reason`; lints as crate attributes instead of Cargo `[lints]`.
- `chrono`; business logic in a handler, extractor, or middleware.

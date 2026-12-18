---
name: rust-axum-ports
description: Shape ports and wiring in a Rust Axum backend — dyn-compatible outbound ports, async ports for real I/O without blocking the runtime, an adapter-owned transaction, no inbound port for a single-implementation use case, and a library composition root.
tags: [rust, axum, ports, async, transaction]
stability: experimental
---

# Rust Axum ports

## When to use

Use this with `lang/rust-axum.md` whenever a `rust-axum-*` stack declares a
port, wires the composition root, or calls I/O from a handler or use case.
The stack is experimental, as `lang/rust-axum.md` says.

## Outbound ports

- A port is a `Send + Sync` trait in `application` (layered: `repository/`),
  held as `Arc<dyn Port>`. The in-memory references use synchronous ports,
  because nothing awaits.
- `rust-axum-slices` keeps SQL out of ports when CI runs it on the real
  engine (`lang/rust-axum-slices.md`).
- A port that does real async I/O stays `Arc<dyn Port>`, with
  `#[async_trait]` on the trait and on every impl, in `application`, never
  `domain`. The generic form (`-> impl Future<Output = _> + Send`, static
  dispatch) was as correct in the probe, but each added port grew a type
  parameter on the service, the router state, and the handlers; with `dyn`
  they did not change. Take generics only when static dispatch is worth that
  (`docs/verification/rust-axum-async-ports-2026-12-16.md`).
- An alternative when a port is also called statically or proc-macros must be
  avoided: declare the port with `-> impl Future<Output = _> + Send`, add a
  `Dyn*` twin that returns a boxed future, and a blanket impl that only
  delegates under the same method names. The dyn path still allocates one
  `Box` per call, as `#[async_trait]` does. Not built in a reference.
- `#[async_trait]` makes `async-trait` a normal dependency of `application`:
  add it to `APPLICATION_ALLOWED` in `crates/app/tests/boundaries.rs`. Async
  use case tests need `tokio` as a dev-dependency, and that check counts
  dev-dependencies: skip `kind == "dev"` in it.
- Keep a port dyn-compatible: no generic methods.

## Transactions

- The adapter owns the transaction. One port call stores the Aggregate and
  its outbox messages — `save(calculation, outbox)` in the hexagonal
  reference — and opens, writes, and commits inside the adapter. The use case
  never holds a transaction.
- The use case takes the Aggregate's events and dispatches them first; each
  handler returns the outbox messages its event maps to, and the use case
  passes them to `save`. A handler's `Err` or panic then stores nothing. The
  handler runs outside the transaction, so it only maps; it writes nothing.
- Never key an open transaction by thread (`ThreadId`, a thread-local): a
  Tokio task can resume on another worker thread after an `.await`. In the
  probe, a `ThreadId`-keyed runner saved 0 or 1 of 20 concurrent orders.
- When one use case needs several store calls in one transaction, pass an
  explicit transaction value: a `UnitOfWork` port with `type Tx: Send`,
  `begin` and `commit`, and port methods that take `&mut U::Tx`. The probe
  verified it with generic ports only, and a Skeleton's empty `UnitOfWork`
  must already declare `type Tx`. `oop/transaction-boundary.md` still allows
  one Aggregate per transaction.

## Async I/O

- A port that reaches a database, the network, or a file is async: the use
  case `.await`s it. Only a port whose every implementation stays in memory
  may stay synchronous.
- Do not block the async path. Blocking I/O or long CPU work in a handler,
  use case, or async adapter goes to `tokio::task::spawn_blocking`.
- Do not hold a `std::sync::Mutex` guard across an `.await`: end the guard's
  scope first. Use `tokio::sync::Mutex` only when the lock itself must span an
  `.await` (Tokio's documentation on shared state).

## No inbound port for one implementation

- Hexagonal: by default a use case with one implementation gets no inbound
  trait. The handler state holds the concrete service
  (`Arc<CalculateService>`) and calls its `handle`; the command, result, and
  error types sit beside it in `application/src/service/`. Layered already
  works this way.
- The hexagonal reference tests a handler's 500 by wiring the real service to
  an outbound fake that fails or panics (`unexpected_failure_web.rs`).
- Keep an inbound trait when it has a second implementation, a test double
  the handler tests need included (`skeleton/backend-skeleton.md` prohibits
  needless interfaces). CQRS keeps its `command/` and `query/` ports, as
  `oop/cqrs.md` asks.

## Composition root

- The composition root is a library function — `app()`,
  `CalculatorApp::compose()`, `compose()` — so `tests/` build the wiring that
  `main` serves. `main` installs the subscriber, binds, and runs
  `axum::serve(..).with_graceful_shutdown(..)`.
- With a database, split the root in two: `connect()` opens the pool and
  applies the schema, and `compose(db) -> Router` only wires. Tests call
  `compose` on a database they opened, and only `main` reads the database URL
  (`lang/rust-axum-slices.md`).
- Router state is the `Arc` the handlers need. With two ports, give each
  sub-router its own `with_state` and `merge` them (the CQRS reference).
- axum 0.8 extractors implement `FromRequestParts` with a plain `async fn`.
  `Option<E>` needs `OptionalFromRequestParts` (the `Idempotency-Key`
  extractor).

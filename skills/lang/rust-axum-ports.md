---
name: rust-axum-ports
description: Shape ports and wiring in a Rust Axum backend — dyn-compatible outbound ports, async ports for real I/O without blocking the runtime, no inbound port for a single-implementation use case, and a library composition root.
tags: [rust, axum, ports, async]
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
- Real async I/O behind `dyn` needs `#[async_trait]` on the port, in
  `application`, never `domain`. A generic port that declares
  `-> impl Future<Output = _> + Send` also works, by static dispatch only.
- Keep a port dyn-compatible: no generic methods. The in-memory references'
  transaction port takes `Box<dyn FnOnce() -> Result<(), PortError> + 'a>`,
  not a generic `run<T>`. That closure is synchronous: it fits the
  in-memory stores, not an async database as it stands.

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
- Router state is the `Arc` the handlers need. With two ports, give each
  sub-router its own `with_state` and `merge` them (the CQRS reference).
- axum 0.8 extractors implement `FromRequestParts` with a plain `async fn`.
  `Option<E>` needs `OptionalFromRequestParts` (the `Idempotency-Key`
  extractor).

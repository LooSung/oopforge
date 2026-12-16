# Rust Axum async ports and transactions — 2026-12-16

Status: scratch probes outside the repository. They decided the port form and
the transaction owner that `skills/lang/rust-axum-ports.md` states. The
references in `examples/` stay synchronous and in-memory.

- Machine: macOS arm64, rustc and cargo 1.100.1 (Homebrew), edition 2024,
  `resolver = "3"`.
- Resolved offline from the local cargo cache: axum 0.8.9, tokio 1.54.2,
  async-trait 0.1.92, sqlx 0.8.6 (`default-features = false`, `sqlite`,
  `runtime-tokio`). Runtime `query`, not the macros.
- Two authors, Codex and Claude, built the probes independently. Variant B was
  built by both, to separate the design from the author.

## The use case

One `PlaceOrder` use case on SQLite files: an `Order` Aggregate (private
fields, `Result` factory, total invariant), an `OrderPlaced` event, and the
tables `orders`, `order_lines`, and `outbox` (`payload NOT NULL`). Three or
more outbound ports, no inbound trait, `POST /orders` and `GET /orders/{id}`.

Every variant ran the same five tests:

1. Commit: the order, its lines, and its outbox row are all stored.
2. Rollback: a failure after the order insert (an outbox `NOT NULL` violation
   raised by a test trigger) leaves no order row.
3. The use case with fakes and no database: success and domain errors.
4. A handler answers 500 when an outbound fake fails, with no inbound trait.
5. On `#[tokio::test(flavor = "multi_thread", worker_threads = 4)]`, 20
   concurrent orders with a `tokio::task::yield_now().await` inside the
   transaction: all 20 orders and 20 outbox rows are stored.

## Variants

One axis changes at a time.

| Variant | Port dispatch | Transaction |
|---|---|---|
| A | `Arc<dyn>` + `#[async_trait]` | the old runner ported to async: a boxed closure, open transactions keyed by `ThreadId` |
| B | `Arc<dyn>` + `#[async_trait]` | the adapter owns it: one `save(order, outbox)` call |
| C | generic, `-> impl Future<Output = _> + Send` | the adapter owns it, as in B |
| D | generic, as in C | an explicit value: `UnitOfWork` with `type Tx: Send`, ports take `&mut U::Tx` |

## Results

Each author's numbers come from their own code; do not compare them across
authors line for line.

| | A (Codex) | B (Codex) | B (Claude) | C (Claude) | D (Claude) |
|---|---|---|---|---|---|
| build, `clippy -D warnings` | pass | pass | pass | pass | pass after one `type_complexity` fix |
| tests | 7 of 8 | 8 of 8 | 21 of 21 | 21 of 21 | 21 of 21 |
| test 5, orders stored of 20 | 1, 1, 0, 0 (four runs) | 20 in four runs | 20 | 20 | 20 |
| production lines | — | — | 815 | 834 | 908 |
| add a port (`PaymentGateway`) | 5 files | 5 files | 9 files, `State` and handlers unchanged | 11 files, a type parameter on `State` and `router()` | 11 files, as C |
| `application` dependencies | `async-trait` | `async-trait` | `async-trait` | unchanged | unchanged |

- **A fails under concurrency.** Its failures were nested-transaction
  refusals ("nested transactions are not supported"), missing transactions
  ("operation requires an active transaction"), and SQLite's "database is
  locked".
  Two tasks on one worker share a `ThreadId`, and a task that resumes on
  another worker after an `.await` loses its key. Sequential commit and
  rollback passed. This rules out a thread-keyed transaction, not every
  closure-based runner.
- **Tasks do move.** In Claude's test 5, 5 to 9 of 20 transactions in B and 7
  to 8 in D committed on a different worker thread than the one they began on.
- **B and C differ only when a port is added.** Correctness was the same.
  With `dyn`, the new port is one more constructor argument; with generics,
  the service, the router state, and the handler bounds each gain a type
  parameter.
- **D costs more.** 74 more production lines and 61 more fake lines than C;
  the `Tx = U::Tx` bound repeats in the service, the handler, and `router()`.
  A Skeleton's empty `UnitOfWork` must already declare `type Tx: Send`: a
  fully empty trait under the final bounds fails with `E0220`.

## The adapter-owned save (B, Claude)

```rust
async fn save(&self, order: &Order, outbox: &[OutboxMessage]) -> Result<(), PortError> {
    let mut transaction = self.pool.begin().await.map_err(PortError::new)?;
    order_rows::insert_order(&mut transaction, order).await?;
    for message in outbox {
        order_rows::insert_outbox(&mut transaction, message).await?;
    }
    transaction.commit().await.map_err(PortError::new)
}
```

An early `?` drops the uncommitted `Transaction`, which rolls it back (test 2).
Only the adapter can put an `.await` inside the transaction, so test 5 used a
test-only cargo feature on the adapter to yield there.

## The boundary check

The hexagonal references' `crates/app/tests/boundaries.rs` reads
`cargo metadata` and counts dev-dependencies. Copied unchanged, it failed all
three of Claude's variants on `tokio`, which async use case tests need as a
dev-dependency. After skipping `kind == "dev"`, C and D passed with the
original allow-list, and B failed only on `async-trait` until it was added to
`APPLICATION_ALLOWED`.

## Decision

- Port form: `Arc<dyn Port>` + `#[async_trait]` for async I/O ports
  (confidence medium).
- Transaction: the adapter owns it, one port call per Aggregate plus its
  outbox (confidence medium to high, for that shape only). Use an explicit
  `Tx` value when one use case needs several store calls in one transaction.

## Not verified

- Performance: `async_trait`'s boxed futures, compile time, binary size.
- `dyn` ports with an explicit `Tx` value; other mixes of the variants.
- A request cancelled mid-transaction, and a panic inside the transaction.
- `SQLITE_BUSY` on a transaction that reads before it writes; Postgres; sqlx
  0.9.
- The outbox relay over SQLite; `archlint.py` and the domain review on the
  probe crates.

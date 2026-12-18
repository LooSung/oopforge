# Rust Axum feature-slice workspace — 2026-12-18

Status: evidence behind the experimental `rust-axum-slices` stack
(`skills/lang/rust-axum-slices.md`, `skills/skeleton/lint-enforcement-rust-slices.md`),
the `archlint.py slices` mode, the slices reading of the domain review, and the
reference `examples/calculator-rust-slices`. Everything below was run on
2026-12-18 on the release candidate; what was not run is listed at the end.

- Machine: macOS arm64, rustc and cargo 1.100.1 (Homebrew), edition 2024,
  `resolver = "3"`, Python 3.12 for the tools (3.9 checked for the fallback).
- Resolved in the reference's `Cargo.lock`: axum 0.8.9, sqlx 0.9.1
  (`default-features = false`, `sqlite`, `runtime-tokio`), libsqlite3-sys
  0.40.0 (bundled SQLite 3.54.1), utoipa-axum 0.3.0, serde 1.0.230,
  serde_json 1.0.157. Runtime `sqlx::query` only, no macros.

## Reference example

From `examples/calculator-rust-slices`:

| Command | Result |
|---|---|
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --locked` | 58 passed, 0 failed |
| `python3 scripts/ci/archlint.py slices examples/calculator-rust-slices` (from the pack root) | `PASS (slices)` |

What the tests show:

- Each feature's SQL runs on SQLite through sqlx: insert and read back,
  duplicate ID refused, `prepare` twice is idempotent, a stale `version`
  write is refused and leaves the row unchanged, `MemoryError::Changed`
  answers 409 `memory_changed`.
- A failing statement emits a `tracing` error event with its cause
  (`crates/calculation/tests/cause_log.rs`).
- A failing `CalculationResults` lookup answers 500, never "absent".
- A non-finite value stored in the memory row answers 500 through
  `Register::restore`, not `{"value":null}`.
- `GET /api/v1/calculations/%FF` answers the 400 `{"code","message"}` envelope.
  With the `PathRejection` mapping changed to 500, that test failed with 500:
  the 400 comes from axum's path rejection (non-UTF-8 after decoding), not
  from the ID parser.
- One route table: each feature returns an `OpenApiRouter`; `server` merges
  them once. Every documented path and method of `openapi()` is routed by
  `compose(db)` (not 404 or 405), and `/v3/api-docs` serves the same document
  `openapi()` builds without a database (`crates/server/tests/routes.rs`).
- `crates/server/tests/boundaries.rs` reads `cargo metadata` and the
  `[workspace.metadata.domainforge]` table: the domain crate has no
  dependencies, features never list each other, only `server` lists features,
  `db` is a private module of `app` and neither `lib.rs` nor any `app` file re-exports
  it past `app`, `sqlx` appears only in `app::db`, every
  member inherits the workspace lints, and every role path names one member.
  Each check is also run on planted violations.

## Clippy `#[expect]` probe

A scratch crate with `expect_used = "deny"`, run with
`cargo clippy --all-targets -- -D warnings`:

| Case | Result |
|---|---|
| `NonZeroU32::new(20).expect(..)` under `#[expect(clippy::expect_used, reason = "..")]` | exit 0 |
| the same `expect` without the attribute | exit 101, `used expect() on an Option value` |
| `#[expect(clippy::expect_used, reason = "..")]` with no `expect` under it | exit 101, `this lint expectation is unfulfilled` |
| `allow_attributes_without_reason = "deny"`, `#[expect(clippy::expect_used)]` without `reason` | exit 101, `` `expect` attribute without specifying a reason `` |
| the same lint, `#![allow(clippy::unwrap_used)]` without `reason` | exit 101 |

So the reason is enforced by Clippy only where `allow_attributes_without_reason`
is denied, as in the slices reference. One reasoned `#[expect]` covers every
`expect` in its item; the count of `expect` calls is not checked.

## serde probe

A scratch crate with serde 1.0.230 and serde_json 1.0.157, two structs with
`#[serde(deny_unknown_fields)]`:

| Input | Result |
|---|---|
| `[1.0, 2.0]` into `Inner { a, b }` | `Ok(Inner { a: 1.0, b: 2.0 })` |
| `{"inner":[1.0,2.0]}` into `Outer { inner: Inner }` | `Ok(..)` |
| `{"a":1,"b":2,"c":3}` into `Inner` | error (unknown field) |

`deny_unknown_fields` refuses an unknown key but not an array, top level or
nested.

## Tools

From the pack root, all exit 0: `test-archlint.py`, `test-archlint-slices.py`,
`test-archlint-slices-cases.py`, `test-review.py`, `test-review-extended.py`,
`test-review-slices.py`, `test-review-slices-cases.py`,
`test-review-method-exceptions.py`, and the
`archlint.py layered` and `cqrs` runs of `.github/workflows/arch-lint.yml`,
whose output is byte-identical to v2.0.0. With Python 3.9, `slices` exits 2
with `archlint: slices needs Python 3.11+` and `layered` and `cqrs` still run.

On two private Rust workspaces with the table added (copies; the originals
were not changed), `archlint.py slices` reported no S0 to S4 finding. Four
planted violations in one of them (`pub mod db;`, `use sqlx::Row;` in `http`,
a feature listing another, the domain listing `axum`) gave S3, S4, S1, and S2.
The `layered` false positive on a slices workspace's `app/service.rs` (seen
with v2.0.0) is gone. The `PUBLIC_MUTABLE_DOMAIN_FIELD` count fell from 112 to
12 in one workspace and rose from 0 to 180 in the other, whose domain crates
v2.0.0 could not see; both remainders are `pub` fields next to a validating
factory or a private field. `METHOD_TOO_LONG` lost only the match-table
functions (4 of 795 in one, 0 of 159 in the other).

## Advisories (checked 2026-12-18, 08:05 UTC)

From crates.io, rustsec.org, and the advisory-db repository:

- sqlx 0.9.1, sqlx-core 0.9.1, sqlx-sqlite 0.9.1: latest, not yanked. The one
  sqlx advisory, RUSTSEC-2024-0363, is patched from 0.8.1.
- libsqlite3-sys: 0.37.0, which sqlx-sqlite 0.9.1 resolved by default in the
  design probe, is affected by RUSTSEC-2026-0459 (bundled SQLite before
  3.54.0; patched from 0.39.0). The reference's lock resolves 0.40.0 (SQLite
  3.54.1), the newest that sqlx-sqlite 0.9.1 accepts (`< 0.41.0`). A project
  on the same sqlx should check its own lock with `cargo tree -i libsqlite3-sys`.
- async-trait 0.1.92 and utoipa-axum 0.3.0: no advisory listed.

## Live run (release candidate, Claude Code)

Claude Code 2.1.352, Opus, a copy of the candidate loaded with
`--plugin-dir` under another name, in an empty folder. Request: a new Rust
Axum service with two features (orders, and stock that orders only check),
SQLite, two people working in parallel.

- It recommended `rust-axum-slices`, with a shared `domain` crate, `web`,
  `store`, one crate per feature, and `server`; the order feature defines the
  stock-check trait and `server` implements it; a lookup failure stays an
  error. It named the condition for SQL without a repository trait (CI runs
  the SQL on SQLite) and stopped for confirmation.
- After approval it built the Skeleton: seven manifests with the
  `[workspace.metadata.domainforge]` table, a CI job that runs the tests on
  SQLite, and the boundary tests (12 passed). `archlint.py slices` on the
  result: `PASS (slices)`. It planted a feature-to-feature dependency, saw S1
  and two tests fail, and reverted it. Clippy with `-D warnings` failed on
  the Skeleton's empty bodies (unused variables and items), which it reported.

## Not verified

- PostgreSQL: no reference runs it; locks, isolation levels, and
  `FOR UPDATE` are not shown.
- Typed pools (`Tx<Role, Mode>`) and the RPITIT port form with a `Dyn*`
  twin: rules only, no reference.
- A FuseForge run that coordinates a Rust Axum backend.
- A live run on Codex or Antigravity with this stack.
- The review's reading of a `Result` alias, a free-function factory, or a
  factory in another file (documented as unseen).

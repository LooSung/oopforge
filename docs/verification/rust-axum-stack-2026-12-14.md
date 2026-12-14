# Experimental Rust Axum stacks — 2026-12-14

Status: scratch probes, the HTTP contract, and the references and enforcement
as of `e2f95ce`. Open items are listed under Not verified.

- Machine: macOS (Darwin 27.2.0). rustc 1.100.1, cargo 1.100.1, clippy 0.1.100
  from Homebrew. `rustup` is not installed, so a `rust-toolchain.toml` pin was
  not verified.
- Resolved (`cargo tree --depth 1`, `Cargo.lock`): axum 0.8.9 (axum-core
  0.5.6), axum-extra 0.12.6, tokio 1.54.2, tower 0.5.3, tower-http 0.7.1,
  serde 1.0.230, serde_json 1.0.157, tracing 0.1.44, tracing-subscriber 0.3.23,
  utoipa 6.0.0 (utoipa-gen 6.0.1), utoipa-axum 0.3.0, async-trait 0.1.92,
  thiserror 2.0.21, uuid 1.29.3. No `chrono` or `dotenvy` in the lock file.
- Edition 2024, `resolver = "3"`. Scratch project outside the repository; `cargo test` and
  `cargo clippy --all-targets -- -D warnings` exit 0.
- Contract source: the Kotlin hexagonal example, copied outside the repository, built
  with `./gradlew bootJar`, run on JDK 21 (Spring Boot 3.5.14), called with curl.

## Versions and advisories (checked 2026-12-14 against crates.io and rustsec/advisory-db)

From `https://crates.io/api/v1/crates/<crate>` and the `crates/<crate>/` folders
of `https://github.com/rustsec/advisory-db`:

- `tokio` 1.54.2 is the latest; RUSTSEC-2026-0384 affects only the yanked 1.54.0.
- `serde_json` ≥ 1.0.157 fixes RUSTSEC-2026-0649 and RUSTSEC-2026-0650.
- `sqlx` 0.9.1 declares `rust-version` 1.94.0 (not run); `jiff` is 1.1.1 (CQRS lock).
- `chrono`: RUSTSEC-2026-0543, informational `unmaintained`, nothing patched.
- `dotenv`: RUSTSEC-2021-0141, `unmaintained`; no `dotenvy` entry (2026-12-14).

## Probes

Rust commands are `cargo test --test <name> -- --nocapture` unless shown.

### P1 — `Json<T>` rejections (`p1_rejections`, `p1_extra_shapes`, `p1_object_only`)

| Request | axum default | Mapped | Kotlin |
|---|---|---|---|
| Malformed JSON, empty body, `1e999` | 400 | 400 | 400 |
| Missing or `null` field, `true` for a number | 422 (missing, `null` run) | 400 | 400 |
| Unknown operator | 422 | 400 | 400 |
| `"operandA":"8"` | 422 | 400 | **201** |
| No `Content-Type`, `text/plain` | 415 | 400 | **500** |
| `application/json; charset=utf-8` | 200 | 200 | not run |
| A 3 MiB body (over the default limit) | 413 | 400 | not run |
| Extra unknown field | 200 | 200 | 201 |
| Array body `[2,"ADD",3]` | **200, accepted** | **accepted** (201 in the app) | 400 |
| Duplicate key | not run | 400 | 201 (last wins) |
| Text after the closing brace | not run | 400 | 201 |
| `"operator":0` | not run | 400 | 201 (ordinal) |

- Default error bodies are `text/plain` and quote field names and serde detail,
  so every rejection needs mapping. `true` was checked in `p2_p3_numbers`.
- A hand-written extractor, `axum_extra::extract::WithRejection`, and
  `#[derive(FromRequest)] #[from_request(via(Json), rejection(ApiError))]` gave
  identical status, content type, and body for every `p1_rejections` case.
- **Decision: the derive:** one declaration plus `impl From<JsonRejection> for
  ApiError`, only axum's `macros` feature, short handler signatures. Hand-written
  is about 14 lines; `WithRejection` adds a crate and repeats both types.
- **Array gotcha:** a serde-derived struct also deserializes from a JSON array.
  Extracting `serde_json::Map` first and then `serde_json::from_value` returned
  400 for the array (probed in a handler, not inside the extractor). It also
  makes duplicate keys last-wins, as Jackson does.

### P2 — numbers and missing operands (`p2_p3_numbers`)

| Input | `Option<f64>` | `f64` |
|---|---|---|
| Field absent, or `null` | `None` | error |
| `8`, `8.5` | value | value (`8` becomes `8.0`) |
| `"8"`, `true`, `1e999` | error | error |
| `18446744073709551616` | value | value |

Kotlin answers a missing or `null` operand with 400 `invalid_request`.
**Decision:** plain `f64` fields; serde rejects absent and `null` itself, and the
P1 mapping turns that into the same 400. No `Option`, no validator crate.

### P3 — number formatting (`p2_p3_numbers`, `headers`)

| Value | serde_json | Kotlin (Jackson) |
|---|---|---|
| 4 | `4.0` | `4.0` |
| `-0.0` | `-0.0` (`0.0` after `x + 0.0`) | `0.0` (normalized) |
| 1e10 | `10000000000.0` | `1.0E10` |
| 1e22 | `1e+22` | `1.0E22` |
| 1e-7 | `1e-7` | `1.0E-7` |
| Result overflow (`1e308 * 10`) | `null` | `"Infinity"` (a string), 201 |

With `rename_all = "camelCase"` the response matched the Kotlin key order and
`4.0` format; large and small values differ in text only. **Decision:** add
`0.0` to each operand (Kotlin normalizes `-0.0`). On overflow the probe returns
`result: null`, which breaks the `number` schema (see Decisions).

### P4 — panics (`p4_panic`)

| Setup | Result |
|---|---|
| `CatchPanicLayer::new()` | 500 `text/plain` `Service panicked` |
| `CatchPanicLayer::custom(handler)` | 500 with the Kotlin `internal_error` JSON; panic message not in the body |
| Correlation middleware added **after** (outside) the panic layer | header present on the 500 |
| Correlation middleware added before (inside) it | header **lost** |

The default panic hook still prints the panic message to stderr. **Decision:**
custom handler, correlation middleware outermost, feature `catch-panic`.

### P5 — tracing subscriber (`cargo run --example p5_silent|p5_subscriber`)

| Program | stdout | stderr |
|---|---|---|
| `tracing::error!`, no subscriber | only the program's own `println!` | empty |
| `error!` before and after `tracing_subscriber::fmt().init()` | only the later `ERROR` line and the `info!` line; no `debug!` | empty |

Output went to stdout, with ANSI colours when redirected. **Decision:** install
the subscriber in `main`; without it every log is lost silently. Libraries do
not; reference tests that read logs scope one with `set_default`.

### P8 — port traits (`p8_ports`, `cargo build` in `compile-fail/*`)

| Shape | Result |
|---|---|
| `async fn` in trait, held as `Arc<dyn Repository>` | `error[E0038]: the trait Repository is not dyn compatible ... because method find is async` |
| `async fn` in trait, generic axum handler | `error[E0277] ... the trait Handler<_, _> is not satisfied` |
| Trait declares `-> impl Future<Output = _> + Send`, impl writes `async fn`, generic handler | builds |
| `#[async_trait]` trait as `Arc<dyn _>` inside an axum handler | builds, returns 200 |
| Synchronous trait as `Arc<dyn _>` | builds and works |

**Decision:** the in-memory references use a synchronous `Send + Sync` trait,
because nothing awaits I/O. A real sqlx adapter needs an `async-trait` port
(keeps `dyn`) or a generic with the explicit `+ Send` future, in `application`
because `domain` cannot take `async-trait`; sqlx was not run. A `Mutex` passes
the lints below with `lock().unwrap_or_else(PoisonError::into_inner)`.

### P9 — utoipa (`p9_openapi`, `cargo tree -i axum`, `cargo tree -d`)

- utoipa 6.0.0 and utoipa-axum 0.3.0 resolve with one axum 0.8.9; only the
  build-time `syn` 2 and 3 are duplicated.
- `OpenApiRouter::with_openapi(..).routes(routes!(calculate)).split_for_parts()`
  gives the router and the spec from one declaration. A plain `.route` serves
  the spec at `/v3/api-docs` (the Java, Kotlin, and NestJS path): 200, OpenAPI
  3.1.0, `/calculations` with its request schema, `Idempotency-Key` header
  parameter, and responses 201, 400, 422.
- A custom extractor needs `request_body = CalculateRequest` written in
  `#[utoipa::path]`, as the probe does; inference without it was not tried.

**Decision:** use the pair.

### P10 — path syntax (`p10_paths`)

`/calculations/{id}` extracts `42`. `/calculations/:id` panics at registration:
`Path segments must not start with ':'. For capture groups, use '{capture}'`.
`/files/*rest` panics the same way and asks for `{*wildcard}`.

### Headers (`headers`)

- An extractor that reads the ID and a handler that echoes it set the header on
  success (200), but a malformed body's 400 had none: the handler never runs.
  **Correlation ID: middleware** (`axum::middleware::from_fn`, about 6 lines
  plus validation, echoed with `headers_mut().insert(..)`), also on 404 and 405.
- **`Idempotency-Key`: a `FromRequestParts` extractor** (about 15 lines) for the
  value and its validation. Replay needs the normalized body, so the store
  stays behind the handler. The probe did not build replay, 409, or audit.

### Clippy scope (`bash clippy-scope/run.sh`)

`cargo clippy --all-targets -- -D warnings` with `unwrap_used` and `expect_used`
denied. "Helper" is a non-`#[test]` function in `tests/`.

| Where the lints are set | `src` | `#[cfg(test)]` | `tests/` |
|---|---|---|---|
| `#![deny(..)]` in `lib.rs` | fires | fires | **silent** |
| `[lints.clippy]` in one package | fires | fires | fires |
| `[workspace.lints.clippy]` + `lints.workspace = true` | fires | fires | fires |
| Workspace member without `lints.workspace = true` | **silent** | **silent** | **silent** |

With `clippy.toml` `allow-unwrap-in-tests` and `allow-expect-in-tests`: `src`
still fires and `#[cfg(test)]` and `#[test]` bodies pass. A `tests/` helper
differs by layout (`bash clippy-scope/variants.sh`, after `run.sh`):

| Layout, `tests/` helper with `unwrap` | Result |
|---|---|
| Package at the workspace root (own `[lints]`, or inherited) | passes |
| Member in a subdirectory, `clippy.toml` at the root or in the member | **fires** |
| Same member, `#![allow(clippy::unwrap_used, clippy::expect_used)]` atop `tests/it.rs` | passes |

A member without `[lints]` printed `cargo::missing_lints_inheritance`, and
`-D warnings` still exited 0 on clean sources. Seed non-literal values:
`Some(1).expect(..)` trips `unnecessary_literal_unwrap` instead.

**Decision:** `[workspace.lints.clippy]` for hexagonal, `[lints.clippy]` for
layered, `clippy.toml` with both `allow-*-in-tests`, no crate attribute; each
hexagonal `tests/*.rs` root with helpers starts with the file-level `allow`.

## Contract (from the Kotlin run)

`POST /calculations` with `Content-Type: application/json` and
`{"operandA": 8, "operator": "DIVIDE", "operandB": 2}` answers 201,
`Content-Type: application/json`, with keys in this order:

```json
{"calculationId":"<uuid>","operandA":8.0,"operator":"divide","operandB":2.0,"result":4.0}
```

`operator` is `ADD`, `SUBTRACT`, `MULTIPLY`, or `DIVIDE` in the request and
lower case in the response. Unknown request fields are ignored.

| Status | Body | When |
|---|---|---|
| 400 | `{"code":"invalid_request","message":"The request is invalid."}` | unreadable body, missing or mistyped field, blank or over-200 `Idempotency-Key` |
| 409 | `{"code":"idempotency_conflict","message":"The idempotency key was already used for a different request."}` | same key, different normalized request |
| 422 | `{"code":"calculation_rejected","message":"The calculation could not be performed."}` | division by zero |
| 500 | `{"code":"internal_error","message":"The request could not be completed."}` | unexpected failure |

- `X-Correlation-Id` is on every response: the trimmed request value (a padded
  `padded-id` came back bare) when it matches `[A-Za-z0-9._:-]{1,128}`, otherwise a new UUID.
- `Idempotency-Key` is optional. The same key with the same normalized request
  (`6` equals `6.0`, key order ignored) replays the first 201 body.
- Audit entry per `POST /calculations`: correlation ID, `calculation.create`,
  and `created`, `invalid_request`, `idempotency_conflict`,
  `calculation_rejected`, or `failed`.

## Decisions

| Question | Decision |
|---|---|
| Wrong `Content-Type` (Kotlin 500) and oversized body | 400 `invalid_request`, as probed |
| Unknown path or method (Kotlin 500; axum 404/405, empty body) | keep axum's |
| Numeric strings, numeric operator, trailing text (Kotlin accepts) | stay strict; list as differences |
| Array body (Rust accepts, Kotlin 400) | reject it with the object-first read, which also accepts duplicate keys as Kotlin does |
| Overflowing result (Kotlin `"Infinity"`, serde_json `null`) | reject as `calculation_rejected` |

## References

At `e2f95ce`, `cargo test --workspace --locked`, Clippy with `--workspace
--all-targets --locked -- -D warnings`, and `cargo fmt --all --check` exit 0 in
each (commits: layered `637d553`; hexagonal `6803fd1`, `6dccb30`; CQRS
`e2f95ce`). Seeds went into a `git archive` copy, then `diff -r` was empty.

| `examples/calculator-rust-*` | `layered` | `hexagonal` | `hexagonal-cqrs` |
|---|---|---|---|
| Tests passed (0 failed) | 17 | 39 | 29 |
| `archlint.py` | `layered src`: PASS | no mode for this layout | `cqrs crates/application/src`: PASS |
| Domain review (from the example root): non-test `.rs` / findings | 19 / 0 | 47 / 0 | 35 / 0 |
| Longest fn / largest `.rs` file, lines | 17 / 102 | 20 / 180 | 20 / 200 |

| Reference: seeded change | What failed |
|---|---|
| Layered: `use crate::repository::…` or `use crate::{repository, service};` in the controller | archlint `L2 controller->repository`; `layers_only_depend_downward` (the `48bd65f` linter passed the second) |
| Layered: `use axum::Router;` in `domain/` | test `domain_is_framework_free` |
| Layered: `use serde::Serialize;` and a `pub` field in `domain/` | the same test (for `serde`); review `DOMAIN_FRAMEWORK_IMPORT`, `PUBLIC_MUTABLE_DOMAIN_FIELD` |
| Hexagonal: `use axum::Router;` in `crates/domain`, with and without the dependency | `domain depends on ["axum"]` and `DOMAIN_FRAMEWORK_IMPORT`; without it, `error[E0432]` |
| Hexagonal and CQRS: `tokio` as a dev-dependency of `domain` | `domain depends on ["tokio"]` (`cargo metadata` lists it with `kind: dev`) |
| Hexagonal: `tokio` in `crates/application` | `boundaries.rs`: `application depends on ["tokio"]` |
| Hexagonal: a member without `[lints]` | `every_member_inherits_the_workspace_lints` |
| Hexagonal: `tests/` without the file-level `allow` | both lints, in 6 files |
| CQRS: `handle` returns `Result<HistorySummary, _>`; a `&mut self` method on the query service | archlint `C2 command-returns-read`; `C1 query-mutation` |
| CQRS: the query side imports the command side | `command_and_query_sides_are_isolated` |
| All three: `unwrap()` and `expect()` in `src/` (layered also `.ok().unwrap()`) | Clippy `unwrap_used`, `expect_used` |
| Scratch crate: a skeleton with `todo!()` bodies | `cargo check` passes; Clippy `-D warnings` fails (two unused parameters, one unread field) |

Since `6dccb30` the hexagonal reference rejects a non-finite operand, closes the
in-memory transaction once in `Drop`, and logs a port failure's cause (same 500
body). Its 201 body equals the Kotlin one apart from the UUID. The three
binaries answered curl alike: 201; 422 (zero divisor, overflow); 400 (array,
numeric string or operator, trailing text, `text/plain`, 3 MiB); 201 (duplicate
key); 405 (`DELETE`); 404 (unknown path); 200 (`/v3/api-docs`); exit 0 on
SIGTERM. READMEs list the Kotlin differences. Found while building:
`from_request(via(Json))` on a non-generic struct extracts `Json<Self>` (hence
`#[serde(transparent)]`), `OpenApiRouter::<S>` needs the state type named, and
the optional `Idempotency-Key` is an `OptionalFromRequestParts` extractor.

## Enforcement

- `48bd65f` added Rust support; `59ac656` fixed what review found.
- `archlint.py layered`: a layer is a folder module (`src/<layer>.rs` beside it
  counts); a controller may not name the repository module by any path.
- `archlint.py cqrs`: no mutating call or `&mut self` in `*query_service.rs`; no
  read-shaped return from `pub`, `pub(...)`, or trait-impl command-service fns.
  Both modes skip `target/`, `tests/`, test files, and `#[cfg(test)]` modules.
- Domain review: framework paths and `pub` fields (named or tuple) in domain
  code; Rust fns join the 20-line method rule.
- Failing first (each commit's test files on its parent's scripts): `48bd65f`
  fails 3 archlint fixtures and 8 review checks, `59ac656` 4 and 5. At
  `e2f95ce`, `test-archlint.py` and both review tests pass.
- Non-Rust output is unchanged from `48bd65f^` to `e2f95ce`: both archlint modes
  on the 12 other example roots (53 lines, from wider runs than CI's) and the
  review detectors on their 354 source files (0 findings).
- CI rows: the `rust` job in `examples.yml`; `layered`, `cqrs` in `arch-lint.yml`.
- An independent review (Gemini 4 Neon, high, in Antigravity) found gaps.
  `59ac656` closed the Rust reader ones: false and missed framework paths,
  missed `pub` fields, signatures, and `pub(crate)` command fns, nested
  comments, and grouped or aliased repository paths. `6dccb30` closed the
  hexagonal ones: the three items above and a one-spelling inheritance check.
- GitHub Actions on `e48e609`: Examples run 49204846893 passed all 15 jobs, the
  three `rust` legs included (Rust 1.100, `--locked`); Harness Smoke passed.
- Installed v1.19.0 (Claude Code 2.1.346, Sonnet): consult named `rust-axum-hexagonal`
  and `lang/rust-axum.md`; FuseForge 0.14.1 craft refused a Rust backend.

## Not verified

- The `rust-toolchain.toml` pin locally (no `rustup`); Java references (Kotlin only).
- `harness-smoke.sh live` and Codex or Antigravity requests for Rust: not run.

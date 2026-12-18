# DomainForge Examples

One domain — a **calculator with history** — implemented across architectures and stacks. Same use case, different structure, so you compare layouts without re-learning the domain.

| Example | Stack | Architecture |
|---|---|---|
| [calculator-java-layered](calculator-java-layered/) | Spring Boot | 3-tier (controller / service / repository) |
| [calculator-java-hexagonal](calculator-java-hexagonal/) | Spring Boot | hexagonal (ports & adapters) |
| [calculator-java-hexagonal-cqrs](calculator-java-hexagonal-cqrs/) | Spring Boot | hexagonal **+ CQRS** overlay (command/query ports, history) |
| [calculator-python-layered](calculator-python-layered/) | FastAPI | 3-tier (router / service / repository) |
| [calculator-python-hexagonal](calculator-python-hexagonal/) | FastAPI | hexagonal / clean |
| [calculator-python-hexagonal-cqrs](calculator-python-hexagonal-cqrs/) | FastAPI | hexagonal **+ CQRS** overlay (command/query ports, history) |
| [calculator-kotlin-layered](calculator-kotlin-layered/) | Spring Boot, Kotlin (experimental) | 3-tier (controller / service / repository) |
| [calculator-kotlin-hexagonal](calculator-kotlin-hexagonal/) | Spring Boot, Kotlin (experimental) | hexagonal (ports & adapters) |
| [calculator-kotlin-hexagonal-cqrs](calculator-kotlin-hexagonal-cqrs/) | Spring Boot, Kotlin (experimental) | hexagonal **+ CQRS** overlay |
| [calculator-typescript-nestjs-layered](calculator-typescript-nestjs-layered/) | NestJS (experimental) | 3-tier folders in the feature module |
| [calculator-typescript-nestjs-hexagonal](calculator-typescript-nestjs-hexagonal/) | NestJS (experimental) | hexagonal (ports & adapters) |
| [calculator-typescript-nestjs-hexagonal-cqrs](calculator-typescript-nestjs-hexagonal-cqrs/) | NestJS (experimental) | hexagonal **+ CQRS** overlay |
| [calculator-rust-layered](calculator-rust-layered/) | Axum, Rust (experimental) | 3-tier modules in one crate |
| [calculator-rust-hexagonal](calculator-rust-hexagonal/) | Axum, Rust (experimental) | hexagonal (ports & adapters), one crate per ring |
| [calculator-rust-hexagonal-cqrs](calculator-rust-hexagonal-cqrs/) | Axum, Rust (experimental) | hexagonal **+ CQRS** overlay |
| [calculator-rust-slices](calculator-rust-slices/) | Axum, Rust (experimental) | feature slices: one crate per feature, its SQL private to it, on SQLite |

## How to read them

1. **Start with `*-layered`** — the simplest: `calculate(a, op, b)` returns the result. Each layer is its own folder.
2. **Compare with `*-hexagonal`** — same calculator, but the use case depends on ports,
   the domain has zero framework imports, and `CalculationPerformed` travels through
   synchronous dispatch into a versioned transactional outbox.
3. **Then `*-hexagonal-cqrs`** — add **history** by laying CQRS *on top of* hexagonal: the command returns only an ID via the write port; queries read `HistorySummary` projections via a separate read port.

> Two different axes: `layered` vs `hexagonal` is **structure** (how dependencies are arranged); `CQRS` is a **pattern** (split read/write) you overlay on either. So it's not a third peer architecture — and it's not "3-tier vs 4-tier" either; hexagonal is not a tier count. We ship CQRS on hexagonal because its ports map cleanly to command/query sides.

## Quick verify

```bash
(cd examples/calculator-java-layered && ./gradlew test --no-daemon)
(cd examples/calculator-java-hexagonal && ./gradlew test --no-daemon)
(cd examples/calculator-java-hexagonal-cqrs && ./gradlew test --no-daemon)

(cd examples/calculator-python-layered &&
  python3 -m venv .venv && .venv/bin/pip install -e ".[dev]" &&
  .venv/bin/python -m mypy && .venv/bin/lint-imports &&
  .venv/bin/python -m pytest)
(cd examples/calculator-python-hexagonal &&
  python3 -m venv .venv && .venv/bin/pip install -e ".[dev]" &&
  .venv/bin/python -m mypy && .venv/bin/lint-imports &&
  .venv/bin/python -m pytest)
(cd examples/calculator-python-hexagonal-cqrs &&
  python3 -m venv .venv && .venv/bin/pip install -e ".[dev]" &&
  .venv/bin/python -m mypy && .venv/bin/python -m pytest)

for r in layered hexagonal hexagonal-cqrs; do
  (cd examples/calculator-kotlin-$r && ./gradlew test --no-daemon)
  (cd examples/calculator-typescript-nestjs-$r && npm ci && npm run check)
  (cd examples/calculator-rust-$r && cargo fmt --all --check &&
    cargo clippy --workspace --all-targets --locked -- -D warnings &&
    cargo test --workspace --locked)
done
(cd examples/calculator-rust-slices && cargo fmt --all --check &&
  cargo clippy --workspace --all-targets --locked -- -D warnings &&
  cargo test --workspace --locked)
```

## Enforced in CI

- `scripts/ci/archlint.py` checks the layered and CQRS examples, and its
  `slices` mode the feature-slice workspace.
- import-linter checks both plain Python layered and hexagonal dependency
  boundaries. For the hexagonal example this means domain independence,
  application independence, and no presentation-to-infrastructure import.
- Gradle tests run ArchUnit for the Java and Kotlin examples; dependency-cruiser
  and oxlint play that role for the NestJS examples (`npm run check` = lint,
  tsc, Vitest unit and e2e, nest build).
- The Rust examples run `cargo fmt --check`, Clippy with `-D warnings`, and
  `cargo test`. A source scan (`tests/architecture.rs`) checks the layered
  one; crate dependencies and `crates/app/tests/boundaries.rs` check the two
  hexagonal workspaces, and `crates/server/tests/boundaries.rs` the slices
  workspace, which also runs its SQL on SQLite.
- Gradle tests run ArchUnit for both plain Java layered and hexagonal examples.
  The hexagonal checks keep the domain framework-free and the application
  independent of adapters.
- The plain hexagonal test suites prove save → pop → dispatch ordering (Rust:
  pop → dispatch → one save, because its adapter owns the transaction), atomic
  state/outbox rollback, versioned integration payloads, and message-ID
  idempotency. Simpler layered/CQRS examples do not record unused events.
- Their HTTP adapters also provide executable production-boundary examples:
  validation, safe errors, idempotent POST replay/conflict, correlation IDs,
  and secret-free audit records. The stores are intentionally in-memory
  references; replace them with durable adapters before real deployment.

These checks run in `.github/workflows/arch-lint.yml` or
`.github/workflows/examples.yml` and block this repository's PRs on failure.

## DomainForge workflow

Pick one stack per project. Start with the [library loan walkthrough](../docs/guides/library-loan/README.md) or Craft:

```text
/domainforge:craft calculate use case in python-fastapi-layered
/domainforge:craft calculator with history using python-fastapi-clean + CQRS
```

---
name: backend-skeleton
description: Skeleton rules for creating the standard package structure and empty types for the chosen backend stack.
tags: [backend, skeleton, java, kotlin, python, typescript, rust]
stability: stable
---

# Backend Skeleton

Contents: When to use · Common rules · Java Spring · Kotlin Spring · Python FastAPI · TypeScript NestJS · Rust Axum · Self-check (right after the skeleton, required) · Prohibited

## When to use

Use this in the Skeleton stage to create the package structure for an **already-chosen stack**.
If there is no stack yet, pick one first via `skills/lang/backend-stack.md`.
Do not invent a per-language layout; follow the standard structure below.

## Common rules

- [ ] Keep the domain at 0 framework imports (Hard Rule).
- [ ] The inbound adapter handles only request/response mapping.
- [ ] The application service handles only orchestration and the transaction boundary.
- [ ] The outbound adapter handles only repository, external API, and messaging implementations.
- [ ] Do not share an API DTO, ORM entity, and domain object as one class.
- [ ] The test folder mirrors the production structure.

## Java Spring

### Layered

```text
src/main/java/com/example/order/
├── controller/
├── service/
├── repository/
├── domain/
├── config/
└── infrastructure/
```

### Hexagonal

```text
src/main/java/com/example/order/
├── domain/
├── application/
│   ├── provided/
│   ├── required/
│   └── service/
├── adapter/
│   ├── web/
│   ├── persistence/
│   └── integration/
└── config/
```

The Java API exposes `/swagger-ui` or `/v3/api-docs` via `springdoc-openapi`.
If JPA is needed, separate the domain model from the JPA entity and convert with a mapper in the adapter.

## Kotlin Spring (experimental)

Same package layout as Java Spring, under `src/main/kotlin/` and
`src/test/kotlin/`. Apply `skills/lang/kotlin-spring.md`: one top-level type per
file named after it, `val`-only domain state, and `TODO()` bodies in the
skeleton.

## Python FastAPI

Apply `skills/lang/python-pydantic.md` to API schemas and the Python build:
declare Pydantic directly, configure mypy with its plugin, and make request
coercion and unknown-field behavior explicit.

### Layered

Split layers by **folder**, not by filename (Hard Rule). Put dependency wiring outside the layers (`app/core/`).

```text
app/calculator/
├── router/        calculator_router.py   # HTTP in/out (no repository import)
├── service/       calculator_service.py  # orchestration
├── repository/    calculation_repository.py
├── domain/        calculation.py
└── schemas/       api_models.py
app/core/dependencies.py                  # wiring
```

### Clean

```text
app/
├── domain/
├── application/
├── infrastructure/
├── presentation/
├── config/
└── shared/
```

FastAPI generates OpenAPI by default. Specify `docs_url`, `openapi_url`, tags, response model, and error schema.
By default, separate SQLAlchemy models from domain objects.

## TypeScript NestJS (experimental)

Apply `skills/lang/typescript-nestjs.md`. Start from `nest new --strict`, then
move each feature module's files into layer folders.

```text
src/calculator/
├── calculator.module.ts          # composition: binds ports to adapters
├── controller/  calculator.controller.ts · calculate.request.ts (zod)
├── service/     calculator.service.ts (+ .spec.ts)
├── repository/  calculation.repository.ts (abstract port) · in-memory-...repository.ts
└── domain/      calculation.ts (+ .spec.ts)
src/configure-app.ts              # validation pipe + /v3/api-docs, shared with e2e tests
test/calculator.e2e-spec.ts       # Supertest through AppModule
```

Hexagonal uses the Java names (`domain/ application/ adapter/`) inside the
feature module. The skeleton leaves `throw new Error('not implemented')` bodies.
Copy `.dependency-cruiser.json` and `.oxlintrc.json` from the matching
reference (`skeleton/lint-enforcement-typescript.md`).

## Rust Axum (experimental)

Apply `skills/lang/rust-axum.md`, `skills/lang/rust-axum-ports.md`, and
`skills/lang/rust-axum-traps.md`; pin Rust 1.100 in `rust-toolchain.toml`.

```text
# rust-axum-layered: one crate, one folder per layer
src/
├── controller.rs + controller/  calculator_controller · router · request, response, api_error
├── service.rs    + service/     calculator_service
├── repository.rs + repository/  calculation_repository (trait) · in_memory_calculation_repository
├── domain.rs     + domain/      calculation · operator · calculation_id · domain_error
├── lib.rs                       composition root: app() -> Router
└── main.rs                      tracing subscriber, listener, graceful shutdown
tests/architecture.rs            layer scan

# rust-axum-hexagonal: a workspace, members = ["crates/*"]
crates/
├── domain/       thiserror and uuid only
├── application/  required/ (outbound ports) · service/ (use case, its command and result)
├── adapters/     web/ · persistence/
└── app/          src/lib.rs (composition) · src/main.rs · tests/boundaries.rs
```

The Rust hexagonal skeleton has no `provided/`: a use case with one
implementation is called directly (`lang/rust-axum-ports.md`). CQRS replaces
`required/ service/` with `command/` and `query/`.
`rust-axum-slices` has no tree here: its crate tree, feature crate, and
composition crate are in `lang/rust-axum-slices.md`.
The skeleton leaves `todo!()` bodies. Verified: `cargo check` passes on them
with unused-variable and dead-code warnings, and
`cargo clippy --all-targets -- -D warnings` fails until Implement uses the
parameters and fields. Copy the boundary or architecture test and the lint
settings from the matching reference (`skeleton/lint-enforcement-rust.md`).

## Self-check (right after the skeleton, required)

Right after creating the structure, print the directory tree and verify and report the following yourself. Do not move to the next stage until it passes.

- [ ] **Each layer is its own folder.** For layered, `controller/ service/ repository/ domain/` exist as real folders.
- [ ] **They are not split only by filename suffix (`*Controller`, `*Service`, `*Repository`) inside one folder.** — that is a violation.
- [ ] Each file is inside its own layer folder (controller files in `controller/`).
- [ ] The test folder mirrors the production structure.
- [ ] Rust: `archlint.py layered src` passes (layered), or `cargo metadata --no-deps` shows `domain` with `thiserror` and `uuid` only and every member has `[lints] workspace = true` (hexagonal), or `archlint.py slices <root>` passes (slices).

To enforce the self-check via the build (import-linter/ArchUnit), follow `skills/skeleton/lint-enforcement.md`.

Example (layered Java, passing):

```text
order/
├── controller/OrderController.java
├── service/OrderService.java
├── repository/OrderRepository.java
└── domain/Order.java
```

Violation (split only by filename in one folder — prohibited):

```text
order/
├── OrderController.java
├── OrderService.java
└── OrderRepository.java
```

## Prohibited

- Do not write method bodies. Leave `UnsupportedOperationException`, `TODO()`, `NotImplementedError`, `throw new Error('not implemented')`, or `todo!()`.
- Do not cram all business rules into the service just because you chose layered.
- Do not create empty adapters or needless interfaces just because you chose hexagonal/clean.
- Do not let the controller/router call the repository directly.
- Do not let the domain import web, persistence, or framework configuration.

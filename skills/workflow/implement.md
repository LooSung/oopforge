---
name: workflow-implement
description: The step after Skeleton. Implement one use case at a time, with tests.
tags: [workflow, ddd]
stability: stable
---

# Workflow — Implement

## When to use
When Skeleton is done. **One use case = one Implement cycle.**
Do not implement several use cases at once.

## Checklist (per use case)
- [ ] Implement domain model methods + unit tests
- [ ] Implement the use case class (orchestration) and its use-case test with port fakes
- [ ] Add to each outbound port only the methods this use case calls
- [ ] Implement port adapters (only the confirmed methods)
- [ ] Implement the inbound adapter (Controller, etc.)
- [ ] For Python FastAPI, apply `skills/lang/python-pydantic.md`
- [ ] At least one integration test; before running it, apply the Persistent
      database item in [`gates.md`](gates.md) Verification
- [ ] Run the stack's static type or compile check
- [ ] Pass human code review

## Implementation order (inside-out)

```
1. Domain model methods + unit tests   <- start here
2. Use case class + use-case test with port fakes
3. Outbound port adapter (Repository implementation, etc.)
4. Inbound adapter (REST Controller, etc.)
5. Integration test
```

Writing the domain first prevents leaking into the framework.

Step 2 confirms the ports. Write the use case against the Design's port
candidates and give its test a fake for each port (an in-memory adapter counts).
A method this use case calls becomes part of the port; a candidate that a later
use case in the Design may call stays a candidate; one no use case calls is
dropped in the last cycle. A port the Design missed is added here. Name each
addition or drop under Design Decisions in the completion report. An outcome
the approved external contract does not list, such as a new error, is an open
question for the user, not a port change.

## Conditional Production Gate

Only when the user explicitly asks about deployment, production, or operational
readiness:

- [ ] Read and apply the
      [Production Readiness gate](production-readiness.md).
- [ ] Implement only the adapter, middleware, configuration, or application-port
      work assigned by that gate.
- [ ] Keep validation protocol rules, safe-error mapping, idempotency, retries,
      timeouts, telemetry, audit, PII handling, and secrets out of the domain.
- [ ] Record unmet controls as deployment blockers or accepted operational risks.

Do not add this gate to an ordinary feature implementation.

## Just before writing: climb the ladder

Before writing each piece, climb the `skills/principles/oop-discipline.md` #7
ladder — if the standard library, a framework default, or an existing dependency
does it, do not hand-write it. But domain structure (Aggregate boundaries,
invariants, the ports a use case calls) is essential complexity and is not cut,
and trust-boundary validation, data loss, and security are not skipped. Leave a
marker with the upgrade path for anything you intentionally defer.

## Test priority

| Kind | Required? | Example tools |
|---|---|---|
| Domain unit test | **required** | JUnit, pytest |
| Use-case test (port fake) | **required** | in-memory fake; Mockito, unittest.mock only to check an outbound call |
| Integration test (incl. DB) | **required** | Testcontainers, pytest-docker |
| E2E | optional | RestAssured, httpx |

A stack whose language skill keeps SQL in a concrete private store (`lang/rust-axum-slices.md`) covers that store with the DB integration test; its use-case tests fake only the traits the stack keeps.

## Prohibited
- **No implementing multiple use cases at once** — one at a time, next after merge.
- **No committing domain logic without tests**
- **No annotations on the domain** — `@Entity`, `@Component`, etc. live only in the infrastructure layer
- **Resist the urge to add CRUD methods** — use business verbs only
- **TDD not required, tests required** — order inside a step is free, but step 2 ends with a passing use-case test

## Definition of Done
- Unit tests + integration tests pass; a required check held for database
  approval means the use case is not done
- Static type or compile check passes
- At least one code reviewer
- Change summary in `CHANGELOG` or the PR description
- Merge before moving to the next use case

## Next step
Merge the completed use case -> repeat the Implement cycle for the next use case.
When all use cases are done -> `workflow-test` for cross-use-case verification.

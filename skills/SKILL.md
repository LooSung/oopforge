---
name: domainforge
description: Guides Java Spring and Python FastAPI backend work, plus experimental Kotlin Spring, TypeScript NestJS, and Rust Axum, with OOP/DDD modeling, layered or hexagonal/clean architecture, and CQRS. Use when building, refactoring, testing, reviewing a diff or pull request, consulting on, or writing one Jira card or the child tasks of one epic or story for a backend service, REST/HTTP API, or business feature in Java, Kotlin, Python, NestJS, or Rust, or for the Craft, Refactor, Consult, Test, Crucible, Review, and Jira workflows.
license: MIT
compatibility: Claude Code, Codex CLI, Antigravity, and Agent Skills-compatible clients with access to the complete DomainForge pack.
metadata:
  stability: stable
---

# DomainForge

When a DomainForge invocation contains `DOMAINFORGE_ACTIVATION_PROBE`, output these
three lines and stop without reading supporting files:

```text
DOMAINFORGE_LOADED
Assumptions
OOP Contract
```

Use this skill when the user asks for DomainForge, DDD/OOP modeling, clean or hexagonal architecture, domain-first implementation, or the `/domainforge:craft` prompt — and also for everyday backend build requests in a supported stack (e.g. "make a calculator", "build an order API"), so they are governed instead of free-formed.

**Stack scope:** DomainForge targets **Java Spring** and **Python FastAPI** backends, plus experimental **Kotlin Spring**, **TypeScript NestJS**, and **Rust Axum**. If a request leaves the language unspecified, steer the user to a supported stack rather than picking one silently. If it targets an unsupported stack (other JavaScript/TypeScript backends, other Rust web frameworks, frontend UI, mobile, CLI), tell the user DomainForge does not apply there — a Next.js app belongs to Compforge; only build it as a plain (non-DomainForge) task if the user explicitly insists. See `lang/backend-stack.md`.

## Command Routing

Treat **`/domainforge:craft`** as the default DomainForge entry point on **Claude Code**. Use **`/domainforge:refactor`** for behavior-preserving cleanup, **`/domainforge:consult`** for advisory work, **`/domainforge:test`** to verify, write, or strengthen tests without changing production behavior, **`/domainforge:crucible`** to run plan → build → refactor → test in one request, **`/domainforge:review`** for prioritized findings on one finished diff, branch, or pull request without changing code, and **`/domainforge:jira`** to write one Jira work card, or the child tasks of one existing epic or story, without touching code.

On **Codex CLI**, do not type DomainForge `/` commands at the composer — Codex reserves `/` for built-ins. Use `/skills` or `$domainforge` → **domainforge**, then `craft: …`, `refactor: …`, `consult: …`, `test: …`, `crucible: …`, `review: …`, or `jira: …` without a leading `/`.

On **Antigravity** (the app or the `agy` CLI), use the same natural-language
intents, such as `Use DomainForge craft: …`. Setup is in
`../docs/setup/antigravity.md`.

## Project vs pack (paths)

- **Pack** — `~/.domainforge` or `$DOMAINFORGE_HOME`; when loaded as a Claude Code plugin, the plugin root (the parent of this `skills/` directory): skills, commands, examples. Not where user app code lives.
- **Target project** — the repo the user is working on; start the agent **from this directory** (`cd your-project && codex`).
- **DomainForge maintenance** — if the user asks to change DomainForge itself, the pack repository is the work target; do not reject it as the wrong directory.
- User file paths (`docs/foo.md`, `@path`, absolute paths) resolve against the confirmed work target. For app work this is the target project, never the pack. If missing, ask for an absolute path — do not search only under `~/.domainforge`.

| Prompt | Read first | Output |
|---|---|---|
| `/domainforge:craft …` (Claude) or `Use DomainForge craft: …` (Codex/Antigravity) | `workflow/craft.md` + `workflow/gates.md` + `principles/oop-discipline.md` | select the smallest OOP path; execute unless advisory only |
| `/domainforge:refactor …` (Claude) or `Use DomainForge refactor: …` (Codex/Antigravity) | `workflow/refactor.md` + `workflow/gates.md` + `principles/oop-discipline.md` | preserve behavior while improving one structural decision |
| `/domainforge:consult …` (Claude) or `Use DomainForge consult: …` (Codex/Antigravity) | `workflow/consult.md` | answer, propose, review, or explicitly write one planning document without implementation changes |
| `/domainforge:test …` (Claude) or `Use DomainForge test: …` (Codex/Antigravity) | `workflow/test.md` + `workflow/gates.md` | verify, write, or strengthen tests within an explicit test-only write scope |
| `/domainforge:crucible …` (Claude) or `Use DomainForge crucible: …` (Codex/Antigravity) | `workflow/crucible.md` + `workflow/gates.md`; each stage's file read on entry | Consult plan → stop for approval → Craft → one independent review → Refactor when earned → Test gap pass; one report |
| `/domainforge:review …` (Claude) or `Use DomainForge review: …` (Codex/Antigravity) | `workflow/review.md` | P1/P2/P3 findings on one diff, branch, or pull request at a recorded base commit; posts only on explicit request |
| `/domainforge:jira …` (Claude) or `Use DomainForge jira: …` (Codex/Antigravity) | `workflow/jira-card.md`; `workflow/jira-children.md` for the children of one existing epic or story | one card, or that parent's `[F.E]` `[B.E]` `[AI]` `[DOC]` tasks; writes to Jira only on explicit request |

Use Craft as the default when the user does not know which path fits. Existing Craft refactor requests remain valid for v2.x compatibility; the explicit Refactor intent narrows authorization to behavior-preserving work. Do not force the full Discovery→Test pipeline for small, focused tasks.

Natural language also works, for example: "Use DomainForge Discovery for the payment domain."

## Workflow Rules

1. Read the routed workflow file before producing output. After context
   compaction, read it again before the next step: files read earlier in the
   session are not re-attached.
2. Read only the relevant OOP or language skill files needed for the task.
3. For `/domainforge:craft`, follow `workflow/craft.md`; it owns classification, OOP Contract, and the execution path. `workflow/gates.md` owns startup, plan input, verification, and the completion report for Craft, Refactor, Test, and Crucible.
4. For an explicit Refactor request, use the `workflow/gates.md` gates, select `workflow/refactor.md` without reclassification, and preserve behavior.
5. For Consult, follow `workflow/consult.md`; default to read-only and write one planning document only after explicit document wording.
6. For an explicit Test request, use the `workflow/gates.md` gates and `workflow/test.md`; never change production behavior or infer E2E.
7. For Crucible, follow `workflow/crucible.md`; it runs the existing workflows in order and stops for plan approval.
8. For Review, follow `workflow/review.md`; report findings on one change and change nothing.
9. For Jira, follow `workflow/jira-card.md` for one issue. When the request creates the children of an existing epic or story, follow `workflow/jira-children.md` instead. Change nothing else.
10. Keep the normal order for new work: Discovery -> Design -> Delivery Plan -> Skeleton -> Implement -> Test.
11. Ask for human approval before moving from one workflow stage to the next.
12. Do not merge planning, implementation, and verification in a single step unless the user explicitly asks.
13. Add `workflow/production-readiness.md` only when the user explicitly asks
   about deployment, production, or operational readiness; ordinary feature
   requests never activate it.

## Supporting Skills

Delivery stages, in order: `workflow/discovery.md` → `workflow/design.md` →
`workflow/delivery-plan.md` → `workflow/skeleton.md` → `workflow/implement.md` →
`workflow/test.md`. Resume and session cut: `workflow/continuity.md`.

Playbooks:
- Feature: `playbooks/feature.md`
- Bug fix: `playbooks/bug-fix.md`
- Extract to a shared core (experimental): `playbooks/extract-to-shared-core.md`

Core OOP:
- Domain model: `oop/domain-model.md`
- Domain Events and Integration Events: `oop/domain-events.md`
- Use-case boundary: `oop/use-case-boundary.md`
- Transaction boundary (one Aggregate per TX): `oop/transaction-boundary.md`
- Transactional Outbox (state change + event in one commit): `oop/outbox.md`
- CQRS (read/write split, medium): `oop/cqrs.md`

Backend stack and skeleton:
- Stack selection (layered or hexagonal/clean): `lang/backend-stack.md`
- Python FastAPI boundary typing and validation: `lang/python-pydantic.md`
- Kotlin Spring Hard Rule forms (experimental): `lang/kotlin-spring.md`
- TypeScript NestJS Hard Rule forms (experimental): `lang/typescript-nestjs.md`
- Rust Axum Hard Rule forms (experimental): `lang/rust-axum.md`
- Rust Axum ports, async I/O, transactions, and wiring (experimental): `lang/rust-axum-ports.md`
- Rust Axum traps and what the checks cannot see (experimental): `lang/rust-axum-traps.md`
- Rust Axum feature-slice workspace (experimental): `lang/rust-axum-slices.md`
- Package structure / skeleton: `skeleton/backend-skeleton.md`
- Lint enforcement (architecture tests): `skeleton/lint-enforcement.md`
- TypeScript NestJS lint enforcement (experimental): `skeleton/lint-enforcement-typescript.md`
- Rust Axum lint enforcement (experimental): `skeleton/lint-enforcement-rust.md`
- Rust Axum slices lint enforcement (experimental): `skeleton/lint-enforcement-rust-slices.md`

Conditional workflow:
- Testing: `workflow/test.md`
- Production readiness (explicit opt-in only): `workflow/production-readiness.md`
- Consultation (experimental): `workflow/consult.md`
- Review (experimental): `workflow/review.md`
- Jira card (experimental): `workflow/jira-card.md`
- Jira children (experimental): `workflow/jira-children.md`
- Standing order and parallel sessions (experimental): `workflow/long-run.md`

Skill maturity is recorded in `stability.json`; current harness and stack
support boundaries are defined by `../docs/reference/support-scope.md`.

Anti-patterns:
- Flat package: `antipatterns/flat-package.md`
- Anemic domain: `antipatterns/anemic-domain.md`
- Fat controller: `antipatterns/controller-fat.md`
- Repository with business logic: `antipatterns/repository-with-business-logic.md`
- God Aggregate: `antipatterns/god-aggregate.md`

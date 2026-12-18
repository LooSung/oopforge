# DomainForge support scope

This document records the currently tested DomainForge scope. It is a compatibility
guide for a skill pack, not a hosted-service SLA.

## Supported backend scope

- Java with Spring: layered and hexagonal references.
- Python with FastAPI: layered and hexagonal references.
- Java and Python hexagonal CQRS references.
- Python Pydantic v2 boundaries with mypy and the official Pydantic plugin.
- Domain modeling, use-case and transaction boundaries, Domain Events,
  transactional outbox, and opt-in Production Readiness.

## Experimental backend scope

These stacks have runnable layered, hexagonal, and hexagonal CQRS references,
`archlint.py` and domain-review coverage, and a second standard tool, but sit
outside the 2.x compatibility promise until promoted:

- Kotlin with Spring (`lang/kotlin-spring.md`), checked with ArchUnit
  ([evidence](../verification/kotlin-typescript-stacks-2026-11-20.md)).
- TypeScript with NestJS (`lang/typescript-nestjs.md`), checked with
  dependency-cruiser and oxlint
  ([evidence](../verification/nestjs-stack-2026-11-25.md)).
- Rust with Axum (`lang/rust-axum.md`, `lang/rust-axum-ports.md`,
  `lang/rust-axum-traps.md`, `lang/rust-axum-slices.md`) in three structures:
  layered by default, hexagonal, and a feature-slice workspace
  (`rust-axum-slices`). Clippy is the second tool: `unwrap_used` and
  `expect_used` are denied outside tests; one item may carry a reasoned
  `#[expect(clippy::expect_used, reason = "...")]`. Only the slices reference
  denies `allow_attributes_without_reason`, so only there Clippy refuses an
  `#[expect]` without a reason. Boundaries are checked by a source scan
  in the layered reference (`tests/architecture.rs`) and by crate dependencies
  and `boundaries.rs` tests in the two hexagonal workspaces
  ([evidence](../verification/rust-axum-stack-2026-12-14.md); async ports and
  transactions: [evidence](../verification/rust-axum-async-ports-2026-12-16.md)).
  The layered and hexagonal references keep data in memory. The slices
  workspace is checked by its `boundaries.rs` tests and `archlint.py slices`,
  and its reference runs its SQL through `sqlx` 0.9 on SQLite; no reference
  runs PostgreSQL ([evidence](../verification/rust-axum-slices-2026-12-18.md)). FuseForge 0.19.0 and later accept a Rust Axum backend; no
  coordinated run yet.

Other JavaScript and TypeScript backends (Express, plain Node) and other Rust
web frameworks are not supported. A Next.js app — pages, components, route
handlers, server actions — belongs to Compforge.

The calculator projects are executable references, not production
frameworks. Their in-memory persistence, outbox, idempotency, and audit adapters
must be replaced by durable shared infrastructure for multi-instance deployment.

## Canonical harness paths

| Harness | Supported load path | Invocation |
|---|---|---|
| Claude Code | `~/.claude/skills/domainforge` and `~/.claude/commands/domainforge` symlinks | `/domainforge:craft …`, `/domainforge:refactor …`, `/domainforge:consult …`, `/domainforge:test …`, `/domainforge:crucible …`, `/domainforge:review …`, or `/domainforge:jira …` |
| Claude Code | `forge` plugin marketplace: `/plugin marketplace add LooSung/domainforge`, then `/plugin install domainforge@forge` | same slash commands |
| Codex CLI | `~/.codex/skills/domainforge` symlink | select `domainforge`, then use the matching `craft`, `refactor`, `consult`, `test`, `crucible`, `review`, or `jira` natural-language intent |
| Antigravity (app and `agy` CLI) | `~/.gemini/config/skills/domainforge` symlink | same natural-language intents |

The marketplace path is **experimental**: install, update, removal, and
positive live probes passed, but a clean negative control is still pending
([marketplace-2026-11-19](../verification/marketplace-2026-11-19.md)). Use
one Claude Code path, not both: the symlinks and the plugin register the same
commands.

Antigravity was probed on `agy` 1.5.28
([antigravity-2026-12-11](../verification/antigravity-2026-12-11.md)). With a
copy of the candidate skills linked at `~/.gemini/config/skills/domainforge`, `agy`
listed that entry and answered the activation probe from the copy. Before the
link it listed no DomainForge entry; after the link's removal it listed none and
did not answer the probe. The link pointed at a copy, not at `~/.domainforge`; the
link `install.sh` creates is covered by the isolated install smoke, and after
v1.18.0 was installed it loaded the pack the same way. Nothing
past the activation probe has run through the global link, and the Antigravity
app has not been exercised.

`harness-smoke.sh live antigravity` links the candidate into a scratch
workspace's `.agents/skills/domainforge` instead. A pass shows that the candidate's
text reached the model with that link present. It does not show that
Antigravity registered the folder as a skill, or that the global link loads.
Its negative control shows little on its own: the same not-loaded clause
returned `OOPFORGE_NOT_LOADED` in one recorded run with the link present. The
check has not been run with DomainForge linked under `~/.gemini/config/skills`.

Crucible's independent review starts one agent through the harness. It has run
live on Claude Code only
([crucible-review-2026-12-11](../verification/crucible-review-2026-12-11.md)).
Where a harness cannot start an agent, Crucible records `Review: not run`.

`doctor.sh` validates files and links. It does not prove agent activation.
Maintainers can run `scripts/ci/harness-smoke.sh live <harness>` with their own
local CLI authentication. A positive run must report the Test route, `auto`
level, and production-code boundary; an isolated negative control must report
`DOMAINFORGE_NOT_LOADED`.
Claude, Codex, and Antigravity reuse their local login state. No provider
credential is stored in the repository.

## Automated evidence

- Pull requests and pushes run packaging/static smoke without provider
  credentials.
- Authenticated live probes are optional maintainer checks, not hosted CI gates.
- Reference, proof, domain-review, and CI detectors use the canonical finding
  IDs documented by the proof protocol.

## Versioning and compatibility

The pack version is the shared version in the two plugin manifests, Git tag,
and changelog. Skill maturity is tracked separately in
[`skills/stability.json`](../../skills/stability.json).

DomainForge 2.x keeps this core usage contract compatible:

- the canonical harness load paths and Craft invocation above;
- the Discovery → Design → Delivery Plan → Skeleton → Implement → Test stage
  order and its human checkpoints;
- the meaning of existing Hard Rules and the OOP Contract fields;
- stable skill paths used by the default execution routes.

For the pack version:

- **major** removes or incompatibly changes that core usage contract;
- **minor** adds compatible skills, checks, examples, stacks, or load paths;
- **patch** corrects guidance, packaging, tests, or documentation without
  changing the contract.

One exception: 1.18.0 removed the Cursor Agent load paths in a minor release.
The Claude Code and Codex CLI paths and invocations did not change. FuseForge
before 0.14.0 requires this pack's Cursor manifest and reports 1.18.0 as
incompatible.

`stable` is a maturity signal, not a promise that every sentence is frozen.
Stable guidance may improve within 2.x when the core contract remains
compatible and user-visible changes are documented. Experimental skills are
outside the compatibility promise.

CLI vendors may make a previously verified path unavailable. Until a clean
local positive/negative smoke re-establishes it, documentation should mark that
path unverified rather than claiming support.

## Not currently supported

Cursor Agent, Saga orchestration, a DomainForge MCP server, additional languages, a listing
in the official Claude plugin directory, a standalone DomainForge CLI, frontend/mobile work, and a claim that
DomainForge universally improves agent output are outside this scope.

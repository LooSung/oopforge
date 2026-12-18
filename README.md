# DomainForge

![CI](https://github.com/LooSung/domainforge/actions/workflows/lint.yml/badge.svg)
![Examples](https://github.com/LooSung/domainforge/actions/workflows/examples.yml/badge.svg)
![License](https://img.shields.io/github/license/LooSung/domainforge)

> **AI ships the feature. DomainForge keeps the architecture.**

DomainForge is a skill pack for coding agents working on **Java Spring** or
**Python FastAPI** backends, with experimental support for Kotlin Spring,
TypeScript NestJS, and Rust Axum. Before your agent writes business logic, it
names the domain model, the use-case boundary, and the ports. Then it checks the
result against measurable Hard Rules, which forbid God Services and framework
code in the domain.

Works with **Claude Code**, **Codex CLI**, and **Antigravity**.

Formerly **OOPforge**, renamed in 2.0.0: [upgrade steps](docs/setup/install.md#upgrade-from-oopforge-1x).

[English](./README.md) · [한국어](./README.ko.md)

## The Forge family

| Pack | For | Stack |
|---|---|---|
| [Compforge](https://github.com/LooSung/compforge) | Frontend | TypeScript + React |
| **DomainForge** (this repo) | Backend | Java Spring · Python FastAPI · Kotlin Spring, TypeScript NestJS, and Rust Axum (experimental) |
| [FuseForge](https://github.com/LooSung/fuseforge) | Frontend, backend, or both | Start here: one set of commands that picks the right pack (experimental) |

Each pack works on its own. In Claude Code, the `forge` marketplace offers all three.

## Install

**New to Forge?** Start with [FuseForge](https://github.com/LooSung/fuseforge). In Claude Code, these two lines also install the other two packs:

```text
/plugin marketplace add LooSung/fuseforge
/plugin install fuseforge@forge
```

To install only this pack, in Claude Code, from the plugin marketplace (experimental):

```text
/plugin marketplace add LooSung/domainforge
/plugin install domainforge@forge
```

If `forge` is already added from another Forge repo, skip the first line.
Plugin files sit outside your project, so allow reading them once:
[read permission](docs/setup/claude-code.md#plugin-marketplace-experimental).

**Codex CLI**, **Antigravity**, or Claude Code without plugins, with the install script:

```bash
bash -c "$(curl -fsSL https://raw.githubusercontent.com/LooSung/domainforge/main/scripts/setup/bootstrap.sh)"
```

The script clones `~/.domainforge` and links it into Claude Code, Codex, and
Antigravity. Pick one path per harness, then restart your agent.
Pinned releases, updates, and removal: [install guide](docs/setup/install.md).

## Use

Start your agent from **your backend project**, not from `~/.domainforge`:

```text
/domainforge:craft Add a single Email value object
/domainforge:refactor Move the loan rules out of the controller without changing behavior
/domainforge:review Review PR 42
```

| Harness | How to call |
|---|---|
| Claude Code | `/domainforge:craft <request>` |
| Codex CLI | `/skills` → **domainforge**, then `Use DomainForge craft: <request>` (no leading `/`) |
| Antigravity | `Use DomainForge craft: <request>` |

## Commands

| Command | Use it for | It never |
|---|---|---|
| `craft` | **Default.** A use case, a value object, a domain bug | Skips required stages or widens scope silently |
| `refactor` | Restructure without changing behavior | Adds features |
| `consult` | Ask, compare, review, or write one plan document | Changes implementation or test code |
| `test` | Run, write, or strengthen tests | Changes production behavior; E2E and infrastructure need approval |
| `crucible` | Plan → build → refactor → test one change in one request, with one independent review of the build | Builds before you approve the plan |
| `review` | P1/P2/P3 findings on one diff, branch, or PR | Changes code or posts to a PR unless asked |
| `jira` | One Jira card, or the child tasks of one epic or story | Touches anything but those issues |

Not sure which one? Use `craft`. It picks the smallest path.

## How it works

1. **Contract first.** Before business logic, Craft states its Assumptions and
   an OOP Contract: aggregates, invariants, use cases, and ports.
2. **Smallest path.** Adding one value object stays small. A new domain or large
   feature goes through the full flow, and you approve each stage:

   ```text
   Discovery → Design → Delivery Plan → Skeleton → Implement → Test
   ```

3. **Checked.** Craft verifies the [Hard Rules](AGENTS.md#hard-rules) before it
   reports done: 300 lines per file, 20 per method, zero framework imports in
   the domain, one Aggregate per transaction.

Stacks: `java-spring-layered`, `java-spring-hexagonal`, `python-fastapi-layered`,
and `python-fastapi-clean`; experimental `kotlin-spring-layered`,
`kotlin-spring-hexagonal`, `typescript-nestjs-layered`,
`typescript-nestjs-hexagonal`, `rust-axum-layered`, `rust-axum-hexagonal`, and
`rust-axum-slices`.
Skeletons include OpenAPI/Swagger UI; the Rust references serve the OpenAPI
document without Swagger UI. Domain Events and the outbox are core; Production
Readiness is opt-in for deployment requests.

### Before → after

```java
// Before: God Service, no domain model, rules scattered, hard to test
@Service
public class CalculatorService {
    public CalculationResponse calculate(CalculateRequest req) {
        repository.save(toEntity(req));
        eventPublisher.publish(...);
    }
}

// After: the domain owns the rule; the use case only orchestrates
Calculation calc = Calculation.perform(id, operandA, operator, operandB);
calculationRepository.save(calc);
calc.popEvents();
```

## Project switches

One line each in your project's `AGENTS.md`:

| Line | Effect |
|---|---|
| `DomainForge continuity: off` | Stop keeping `.craft/` work notes. By default, execution tasks keep them and resume unfinished work before editing. |
| `DomainForge work dir: <path>` | Keep work notes somewhere other than `.craft/` |
| `DomainForge live run: on` | Let Craft and Refactor launch the app to check it |
| `DomainForge branch check: off` | Do not stop to ask before editing on `main`, `develop`, or the default branch |
| `DomainForge independent review: off` | Do not start the read-only reviewer after Crucible's Build |
| `DomainForge cleanup pass: on` | Let Refactor run `/simplify` after verification |

For non-blocking PR feedback in your backend, copy
[`templates/github/domainforge-domain-review.yml`](templates/github/domainforge-domain-review.yml).
Blocking gates are opt-in; see the
[reviewer checklist](docs/reference/reviewer-checklist.md#enforcement-policy).

## Learn more

- [Library loan walkthrough](docs/guides/library-loan/README.md): Discovery → Test, step by step
- [Examples](examples/README.md): sixteen runnable calculators (Java, Python, and experimental Kotlin, TypeScript NestJS, and Rust Axum × layered, hexagonal, hexagonal-CQRS, plus a Rust feature-slice workspace)
- Setup: [Claude Code](docs/setup/claude-code.md) · [Codex](docs/setup/codex.md) ·
  [Antigravity](docs/setup/antigravity.md) · [Install, update, remove](docs/setup/install.md)
- [Support scope](docs/reference/support-scope.md) ·
  [Proof runs](docs/proof/README.md), neutral ones included; no general
  effectiveness claim · [All docs](docs/README.md)
- [Changelog](CHANGELOG.md) · [Contributing](.github/CONTRIBUTING.md) ·
  [Agent notes for maintainers](AGENTS.md)

## License

MIT

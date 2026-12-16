---
name: workflow-delivery-plan
description: Consolidate everything from requirement confirmation to implementation order, tests, review, and release risks into one execution plan.
tags: [workflow, planning, delivery]
stability: stable
---

# Workflow — Delivery Plan

Contents: When to use · Purpose · Checklist · Review Focus · Conditional Production Gate · Output · Prohibited · Next step

## When to use
After Discovery/Design, or when requirements have arrived but the scope and contract are too unclear to implement directly.
Merge the existing tech spec and kickoff docs into **one execution plan**.

## Purpose
- Make clear what to build.
- Make clear what not to build.
- Agree on the order to implement and verify.
- Surface the risks to check before review, commit, merge, and release.

## Checklist
- [ ] Write a Problem 1-Pager: Background, Problem, Goal, Non-goals, Constraints
- [ ] Define use cases and success criteria
- [ ] If there is an external contract (API/CLI/UI), define inputs/outputs/errors
- [ ] Separate the responsibilities of domain model, application service, ports, and adapters
- [ ] Break the implementation order into small steps
- [ ] Test strategy: unit, integration, E2E checkpoints
- [ ] Review Focus: inputs the contract implies that no test above names
- [ ] Review checklist: file size, layer dependencies, domain rules
- [ ] Draft commit/push/MR/release notes
- [ ] Rollback or revert strategy

## Review Focus

A contract implies inputs that none of its examples show: a boundary value, an
empty or duplicate input, a repeated request, a state reached out of order.
List the ones the test strategy does not name. Give each its expected result
and the test that will hold it. An input whose result nobody has decided goes
to Open Questions instead. With none, write `none — <why>`.

Build and Test write these tests. Review checks that each one exists.

## Conditional Production Gate

Only when the user explicitly asks about deployment, production, or operational
readiness:

- [ ] Apply the single
      [Production Readiness gate](production-readiness.md); an ordinary feature
      plan must not activate it.
- [ ] Add adapter owners, acceptance evidence, blockers, and accepted
      operational risks to the delivery plan.

Omit this section from ordinary plans.

## Output

Save to `docs/delivery-plan.md` or `docs/<domain>/delivery-plan.md`:

```markdown
# <Feature> — Delivery Plan

## Problem 1-Pager
- Background:
- Problem:
- Goal:
- Non-goals:
- Constraints:

## Scope
- In:
- Out:

## Contract
- Use cases:
- Inputs:
- Outputs:
- Errors:

## Responsibility Map
| Concern | Domain | Application | Infrastructure | Interfaces |
|---|---|---|---|---|
|  |  |  |  |  |

## Implementation Order
1. Domain model / value objects
2. Application use case + use-case test with port fakes (confirms port methods)
3. Outbound adapters
4. Inbound adapter / interface layer
5. Integration and E2E checks

## Test Plan
- Unit:
- Integration:
- E2E:

## Review Focus
- <input no test above names> → <expected result> — test: <level, name>

## Review / Merge / Release
- Review checklist:
- Commit summary:
- MR notes:
- Deploy risks:
- Rollback:

## Production Gate (only when explicitly requested)
- Deployment context:
- Adapter owners:
- Acceptance evidence:
- Blockers / accepted operational risks:

## Open Questions
- 
```

## Prohibited
- **Do not write it like an implementation result report** — organize what is to be done.
- **Do not write an unconfirmed contract as if confirmed** — if unknown, leave it in Open Questions.
- **Do not force company/framework-specific rules** — follow only the rules in the project `AGENTS.md`.
- **Do not list long file paths** — responsibility boundaries and order matter more.

## Next step
After user approval -> `workflow-skeleton`, or a small `workflow-implement` directly.

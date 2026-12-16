---
name: workflow-gates
description: Shared startup, plan input, verification, and completion report for Craft, Refactor, Test, and Crucible.
tags: [workflow, oop]
stability: stable
---

# Workflow — Gates

Craft, Refactor, Test, and Crucible open and close with these gates. Each
workflow adds only its own steps; none repeats them.

## Startup

1. **Resume** (`continuity.md`): list `.craft/`. If previous work exists, read
   `next-session-prompt.md` first and **emit the Resume block before any other
   output** — even if the user did not mention it. Re-scope an inherited prompt
   to one decision (under a standing order, read `long-run.md`: its bundle is
   the scope); it is evidence, not a session scope. If none exists and this
   is an execution task (feature, refactor, bug fix), create
   `.craft/<kind>-<slug>.md` and announce it in one line. Skip this for advisory
   or tiny tasks, or when `AGENTS.md` contains `DomainForge continuity: off`.
2. Confirm the **work target**. For app work it is the backend repo, not the
   DomainForge **pack** (`~/.domainforge`, skill paths). If `pwd` is the pack root
   during app work, confirm the agent was started from the target project. When
   maintaining DomainForge itself, the pack root is the target.
3. **Branch**: on `main`, `develop`, or the default branch, **stop before the
   first edit and ask** whether to work there. With no work branch, ask whether
   you create one (`feature/…`, `refactor/…`, `bugfix/…`) or the user does. A
   delegated run does not ask; it uses the branch its prompt names. Skip when
   `AGENTS.md` contains `DomainForge branch check: off`.
4. Resolve a path the user gives (`@…`, absolute, or relative) against the work
   target (current directory or git root), never under `{pack}/docs/…` or
   `~/.domainforge/…`. If it is missing,
   confirm the absolute path or project root with the user.
5. **Read narrowly**: in target code and logs, search first, read only the
   needed range, and print only summaries and failures. Read plans, work docs,
   rules, and skill files whole.
6. If you skip any step, leave a one-line reason.

## Plan input

When the user names an approved plan — a Delivery Plan, Design, or planning
document from Consult — or the work doc links one, read it before the code:

- Decisions it records are settled. Do not ask them again.
- Assumptions list only what the plan left open. A Contract cites the plan's
  sections instead of restating them.
- A conflict between the plan and the code is a stop: report it and ask.

A draft or unapproved plan is evidence, not a decision.

## Verification

- Complete the chosen workflow's checklist (each step should have a `verify:`).
- Check the project's stated rules (`AGENTS.md` or
  equivalent) against the changed files and name them.
- Confirm **Scope drift** is `none`, or list every out-of-request change with a
  reason.
- Run the tests the change needs. Record reproducible commands, toolchain
  identity (interpreter path or version, required env vars), and results. Do not
  re-run a check already recorded in this run unless code changed since.
- A run counts only if it ran: test count above zero, expected names present,
  no old result file read. Force a rerun when the change lies outside the
  build's inputs (environment variables, runtime flags).
- Report an unobserved cause as an assumption, not a fact
  (`oop-discipline` #11).
- **Live run** (`test.md`) is opt-in: start the server only when the user asked or
  `DomainForge live run: on` is set. Otherwise report `Live run: not run` and what
  to check by hand.
- **Persistent database** (local too): before a test, script, startup, or live
  request, check if it changes schema or data (migration, seed, rollback). That
  needs the user's request naming target and scope; SQL files, green builds,
  approved plans, and Live run opt-in do not count. Show target, change, and
  undo; wait. Hold only steps that may write unapproved; run the rest.
  Never undo a DB mistake unasked. Exempt: DBs tests create and drop.
- For any failed or skipped check, give the reason and the risk.

## Completion report

Small path (Craft's **Size gate**) — three lines:

```markdown
Changed: <file — what changed>
Verified: <command and result | not run — why>
Scope drift: none | <change — why>
```

Standard path:

```markdown
## Design Decisions
-

## Verification
- Tests:
- Project rules:
- Scope drift: none | <file/change — why>

## Remaining Risks
-
```

Add `## Environment Facts` only when this session learned one: something the
next session would otherwise relearn the hard way, such as a hook that breaks
the local server or a check slow enough to run once at the end. Offer to add it to
the target project's `AGENTS.md`, and add it only after the user agrees. Never
keep it only in agent memory or in `.craft/`.

**Completion gate**: if a continuity work doc exists, update it
(Status/Progress/Decisions) before reporting done. If the unit is done but work
remains, write `.craft/next-session-prompt.md` before reporting done — do not
wait to be asked (`continuity` Session cut).

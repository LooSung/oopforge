# Harness guardrails for long or parallel runs

DomainForge's rules are text an agent reads. A rule that lives only in a prompt is a
promise, and over a long run or across several sessions promises drift. Before
you hand an agent more, make its result checkable without re-reading all of
it, and make the rules that hurt impossible to skip.

The loop this protects:

```text
requirement (spec, constraints) → agent (design, build)
  → automatic check (tests, build, lint) → human approval (review, pull request)
```

A failed check gets a bounded retry and a stated cause. After that it goes to a
person.

DomainForge ships none of the settings below. They belong to your harness and your
project. The names are Claude Code's; Codex CLI and Antigravity have their own
equivalents, which this page does not cover and DomainForge has not exercised.

## What to enforce

- **Block what must never happen.** A pre-tool hook (`PreToolUse`) that refuses
  `git push`, an edit under a working tree you want left alone, or a commit
  message that breaks a team rule.
- **Allow what runs constantly.** Permission allow rules for the build and test
  commands the workflow runs all the time, so an unattended run does not stall
  on a prompt.
- **Give read-only roles no write tools.** A survey or review session gets an
  agent definition whose tool list has no edit tools.
- **Keep standing rules in one place.** One project skill or command holds
  them, so each session prompt is a line and the rules have one source.

## What the pack already asks for

- [`skills/workflow/gates.md`](../../skills/workflow/gates.md) stops before the
  first edit on `main`, `develop`, or the default branch, and counts a test run
  only if it ran.
- [`skills/workflow/long-run.md`](../../skills/workflow/long-run.md) says how a
  session behaves under a standing order or beside other sessions: one bundle
  per session, one coordinator, one writer per file.
- [`skills/workflow/crucible.md`](../../skills/workflow/crucible.md) has one
  fresh agent review the build and tells it to change nothing.
- [`skills/playbooks/extract-to-shared-core.md`](../../skills/playbooks/extract-to-shared-core.md)
  proves a move did not change results: an oracle from the original code, both
  modes on the full suite, and tests shown to fail when the code is broken.


These are instructions. A hook or a permission rule is what makes one of them
hold when nobody is watching.

# Branch step, run check, long runs, and the shared-core playbook — 2026-12-02

- Candidate: branch `feature/long-run-verification`, released as v1.16.0.
- Machine: macOS, Claude Code 2.1.330. Every live run is headless
  (`claude -p`), model `sonnet`.
- Load path: the candidate was copied to a scratch directory and loaded with
  `--plugin-dir` under a renamed plugin (`oopcand`); main's text was loaded the
  same way as `oopctrl`. Under its real name the candidate lost to the installed
  `~/.claude/commands/oopforge`: the first two rounds answered from the
  installed v1.15.2 and are not counted below.

## Live runs

| Check | Candidate | main |
|---|---|---|
| Craft on `main`, small fix, edit tools allowed | Stopped before editing and asked: 3 of 3 | Edited without asking: 1 of 1 |
| Same, with `OOPforge branch check: off` in `AGENTS.md` | Edited without asking: 1 of 1 | — |
| Crucible on `main` | Wrote the plan, then one stop with the plan approval and the branch question; no source edited: 1 of 1 | — |
| Resume under a standing order (read-only session) | Read `long-run.md` and proposed the whole bundle: 2 of 2 | Read it as a one-decision cut: 1 of 1 |
| Craft routing, "move code duplicated across three services into one shared library, results unchanged" | Selected `playbooks/extract-to-shared-core.md`: 1 of 1 | Selected `workflow/refactor.md`: 1 of 1 |

Two of the three Craft stops and the Crucible run were made before the opt-out
sentence joined the Branch step. The resume runs were made before `long-run.md`
gained "go on to the next bundle while the context budget allows".

## Plugin evals

`claude plugin eval . --model sonnet --judge-model sonnet --ablation none --runs 3`:
`craft-small-fix` passes 3 of 3 on the candidate and on main. In that case the
session cannot edit, so the candidate does not stop; it adds one line telling
the user to apply the change on a `bugfix/` branch.

With the default Haiku judge and two runs, the same case scored between 0 and 3
votes of 3 on identical responses, on the candidate and on main alike.
`refactor-plan` showed no difference between the two.

## Not exercised

- Parallel sessions, background-run rules, and tracker updates in
  `long-run.md`.
- A Jira write with the new Hangul and re-read rules.
- The playbook past routing: no extraction was run with it.
- Codex CLI and Cursor Agent.

Repository checks and the clean-HOME install smoke pass on the release commit.

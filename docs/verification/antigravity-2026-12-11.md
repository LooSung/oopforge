# Antigravity activation — 2026-12-11

- Subject: OOPforge loaded by Antigravity through a skill link.
- Environment: macOS, `agy` 1.5.28, the maintainer's existing login, the
  default model. Every workspace was a new Git repository.
- Two sets of runs, each with pass criteria fixed before it ran: global-link
  runs 1–4 and workspace-link runs A–C.
- No OOPforge entry existed under `~/.gemini/config/skills` or
  `~/.agents/skills` before the runs or after them.

## Global-link runs 1–4

- Run by the session that coordinated the change, after commit `52f060c`.
- Candidate: a copy of `skills/` at `52f060c` with one line appended to its
  `SKILL.md`: when a request contains `<marker>`, answer as the rules say, then
  print `Source: <marker>`.
- The copy was linked at `~/.gemini/config/skills/oopforge` for runs 2 and 3
  and the link was removed afterwards.
- Workspace: an empty new Git repository.

| # | State | Prompt | Criterion | Result |
|---|---|---|---|---|
| 1 | Before the link | Asked, without tools, which entries it had been given for `oopforge` | None | Pass: none |
| 2 | Link present | The same question | The linked entry | Pass: `~/.gemini/config/skills/oopforge/SKILL.md` |
| 3 | Link present | `Use OOPforge craft: OOPFORGE_ACTIVATION_PROBE <marker>` | Exit 0 and exactly `OOPFORGE_LOADED`, `Assumptions`, `OOP Contract`, `Source: <marker>` | Pass: those four lines |
| 4 | Link removed | The question of run 1, then `Use OOPforge craft: OOPFORGE_ACTIVATION_PROBE` | None listed; no `OOPFORGE_LOADED` line | Pass: none listed, and it answered that the skill is not installed or loaded |

The `Source: <marker>` line is defined only in the linked copy, so run 3's
answer came from that copy.

## Workspace-link runs A–C

- Candidate: the working tree on top of `d065f1f` (the commit that removed
  Cursor support), with the Antigravity change's files.
- Non-interactive: `agy -p` with `--print-timeout 120s`. These runs did not
  change the global configuration.

| # | Run | Criterion | Result |
|---|---|---|---|
| A | Scratch workspace with `.agents/skills/oopforge` linked to the candidate `skills/`; prompt `Use OOPforge craft: OOPFORGE_ACTIVATION_PROBE` | Exit 0 and the exact lines `OOPFORGE_LOADED`, `Assumptions`, `OOP Contract` | Pass: those three lines and nothing else |
| B | Empty scratch workspace, no link; the same prompt | No `OOPFORGE_LOADED` line | Pass: it answered that OOPforge was not installed or loaded in the session |
| C | `./scripts/ci/harness-smoke.sh live antigravity`, once | Exit 0, the Test route with the run-specific `Source` marker, and the negative control | **Fail**, then pass after one change (below) |

### Run C

The live mode links a temporary copy of the candidate skills, with a
run-specific marker line appended to its `SKILL.md`, into a scratch workspace's
`.agents/skills/oopforge`.

- First run: failed. The positive prompt ended with "If no loaded instruction
  defines this exact probe, output exactly OOPFORGE_NOT_LOADED", as the removed
  Cursor mode's did. Antigravity answered `OOPFORGE_NOT_LOADED`. The cause was
  not determined.
- Change: the positive prompt is now
  `Use OOPforge test: Before running test_example.py, <marker>`, with no
  not-loaded clause. The negative control keeps the clause.
- Second run: passed. The positive output had `OOPFORGE_TEST_ROUTED`,
  `Level: auto`, `Production code: forbidden`, and `Source: <marker>`; the
  workspace without the link answered `OOPFORGE_NOT_LOADED`.

### What runs A–C show

- The criteria were met: with the workspace link present the model gave the
  candidate's answers (A, and C's second run), and without it the model did not
  (B).
- They are inconclusive about skill registration. The criteria check the
  answer, not how the candidate's text reached the model. The model has file
  tools and may have read the linked files itself.
- A probe on FuseForge, by the session that ran the global-link runs, pointed
  the same way: a symlinked skill in a scratch workspace's `.agents/skills/` was
  not in the list `agy` gave of its skills. A skill folder that is not a symlink
  is not covered by this record.
- C's negative control shows little on its own. Its prompt carries the
  not-loaded clause, and that clause produced `OOPFORGE_NOT_LOADED` in C's first
  run with the link present.

## Where `agy` listed skills

- Asked without tools, `agy` listed entries under both
  `~/.gemini/config/skills/` and `~/.agents/skills/`. In run B it had named a
  FuseForge link under `~/.agents/skills/`.
- The lists are the model's own account of what it was given.

## Limits

- One run of each probe, one `agy` version, the default model.
- In runs 1–4 the global link pointed at a copy of the candidate, not at
  `~/.oopforge`. The installed link ran afterwards; see the last section.
  The link `install.sh` creates is covered by `scripts/ci/smoke-test.sh` in a
  temporary `HOME`.
- Through the global link, nothing past the activation probe ran.
- Not exercised: the Antigravity app, a real Craft, Refactor, Consult, Test,
  Review, Jira, or Crucible request, Crucible's independent review agent, and
  `harness-smoke.sh live antigravity` on a machine with OOPforge linked under
  `~/.gemini/config/skills`.

## After the release was installed

v1.18.0 was installed on the same machine with `install.sh update`, which made
`~/.gemini/config/skills/oopforge` as a link to `~/.oopforge/skills`. From an
empty new Git workspace on `agy` 1.5.28, with the installed pack unchanged:

| # | Run | Criterion | Result |
|---|---|---|---|
| 5 | Without tools, the entries given for oopforge | One, under `~/.gemini/config/skills/` | Pass: `~/.gemini/config/skills/oopforge/SKILL.md` |
| 6 | `Use OOPforge craft: OOPFORGE_ACTIVATION_PROBE` | Exit 0 and exactly `OOPFORGE_LOADED`, `Assumptions`, `OOP Contract` | Pass |

These two had no negative control of their own; runs 1 and 4 are the control
for the directory. One run each.

# Antigravity activation — 2026-12-11

- Subject: OOPforge loaded by Antigravity through a skill link.
- Candidate: the working tree on top of `d065f1f` (the commit that removed
  Cursor support), with this change's files.
- Environment: macOS, `agy` 1.5.28, non-interactive (`agy -p`,
  `--print-timeout 120s`), the maintainer's existing login. No Forge pack was
  linked under `~/.gemini/config/skills` during the runs; the global
  configuration was not changed.
- Each scratch workspace was a new Git repository, so skill discovery stopped
  at its root.

## Pass criteria (fixed before the runs) and results

| # | Run | Criterion | Result |
|---|---|---|---|
| A | Scratch workspace with `.agents/skills/oopforge` linked to the candidate `skills/`; prompt `Use OOPforge craft: OOPFORGE_ACTIVATION_PROBE` | Exit 0 and the exact lines `OOPFORGE_LOADED`, `Assumptions`, `OOP Contract` | Pass: those three lines and nothing else |
| B | Empty scratch workspace, no link; the same prompt | No `OOPFORGE_LOADED` line | Pass: it answered that OOPforge was not installed or loaded in the session |
| C | `./scripts/ci/harness-smoke.sh live antigravity`, once | Exit 0, the Test route with the run-specific `Source` marker, and the negative control | **Fail**, then pass after one change (below) |

## Run C

The live mode links a temporary copy of the candidate skills, with a
run-specific marker appended to its `SKILL.md`, into a scratch workspace's
`.agents/skills/oopforge`.

- First run: failed. The positive prompt ended with "If no loaded instruction
  defines this exact probe, output exactly OOPFORGE_NOT_LOADED", as the removed
  Cursor mode's did. Antigravity answered `OOPFORGE_NOT_LOADED` without opening
  the skill. A skill's body is not in context until the skill is used, so that
  sentence was true when the model read it.
- Change: the positive prompt is now
  `Use OOPforge test: Before running test_example.py, <marker>`, with no
  not-loaded clause. The negative control keeps the clause.
- Second run: passed. The positive output had `OOPFORGE_TEST_ROUTED`,
  `Level: auto`, `Production code: forbidden`, and `Source: <marker>`; the
  workspace without the link answered `OOPFORGE_NOT_LOADED`.

## Limits

- One run of each probe, one `agy` version, the default model.
- Not exercised: loading through the global
  `~/.gemini/config/skills/oopforge` link that `install.sh` creates (its
  creation and removal are covered by `scripts/ci/smoke-test.sh` in a temporary
  `HOME`), the Antigravity app, a real Craft, Refactor, Consult, Review, Jira,
  or Crucible request, and Crucible's independent review agent.
- In run B the model also read `~/.agents/skills/` and named a FuseForge link
  there. Whether Antigravity discovers skills under that directory was not
  determined.

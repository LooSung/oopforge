# Crucible's independent review, Review Focus, and the switch — 2026-12-11

- Candidate: branch `Upgrade`, released as v1.17.0.
- Machine: macOS, Claude Code 2.1.341. Every run is headless (`claude -p`),
  model `sonnet`, project settings only, no MCP servers, edits accepted, and a
  fixed list of shell commands allowed.
- Load path: the candidate was copied to a scratch directory and loaded with
  `--plugin-dir` under a renamed plugin (`oopcand`), so the installed pack
  could not answer.
- Project: a copy of `examples/calculator-python-layered` as its own Git
  repository on a `feature/` branch; a fresh copy for each run.
- Request, in Korean: add `GET /api/v1/calculations/{id}`, with 404 for an
  unknown ID. Two turns: the request, then "approved, on this branch, to the
  end".

## Runs

One run per row. Each cell is what the transcript shows.

| Run | Observed |
|---|---|
| First wording: the plan stage only named the Review Focus | Crucible did not read `workflow/delivery-plan.md`. The plan's Review Focus held three review questions, with no expected result and no test. The run was stopped at the approval stop and the definition moved into the plan stage. |
| Full run, released wording | **Plan:** read `workflow/delivery-plan.md`; the Review Focus listed two inputs the request did not name, each with its expected result and test; the one whose result the request had not decided was also asked at the approval stop. **Review:** after the Build commit, one agent of a type without edit tools, given the path of `workflow/review.md`, the plan path, and the commit range, and told to change nothing. It changed nothing. **Finding:** one P2 — a Review Focus input with no test, `Next: test`. **After:** the test was added in the Test stage, in its own commit; no second review; the report carried the `Review:` line. |
| Same request, `OOPforge independent review: off` in `AGENTS.md` | No agent was started. The plan said the review would be skipped, and the report said `Review: off`. The Test stage still added the Review Focus tests. |
| Resume after Build, with a defect planted by hand | The Build commit returned the two operands swapped on GET, under tests that used equal operands. **Review:** one agent without edit tools; P1 for the swapped operands, P2 for a Review Focus input with no test. **After:** the tests were changed to unequal operands and run red, the code was fixed and run green, and both went into one fix commit; the P2 test followed in the Test stage; no second review. |

In both runs with a review, the reviewer also ran the project's tests and
`archlint.py`; in one it called the harness bug reviewer. Neither ran the pack
reviewer: one lacked permission for the command, and the other judged the
temporary worktree it creates to be outside "change nothing". Both said so
under **Not checked**.

## Time and cost

| Run | To the approval stop | Approval to the end | Whole run |
|---|---|---|---|
| Full run, review on | 49 s | 135 s | $0.72 |
| Review off | 43 s | 64 s | $0.44 |
| Resume after Build, planted defect | — | 93 s | $0.46 |

One run each, and the two full runs made different plans, so this is one pair
and not a measurement of what the review costs.

## Not exercised

- A finding that no test reproduces, a `refactor` finding, and a P1 or P2
  finding without a `Next` line.
- The stop after three failed fixes.
- A harness that cannot start an agent.
- Codex CLI and Cursor Agent.

Compforge ran the same text once on a frontend project; its record is in that
repository's `docs/verification/`.

Repository checks and the clean-HOME install smoke pass on the release commit.

# Rust review eval case — 2026-12-14

`evals/review-rust-pasted-diff/` asks for an OOPforge review of a pasted Rust
Axum diff (a loan service in a hexagonal workspace) with four planted defects:

1. the `domain` crate depends on `sqlx` and `serde`;
2. the `Loan` aggregate has a `pub` field, `returned_at`;
3. `main.rs` serves without a `tracing_subscriber`, so `tracing::error!` and
   `tracing::info!` output is lost;
4. `get_loan` calls the repository from the controller.

The diff's code, with `lib.rs` files, the remaining manifests, and the
in-memory repository added in a throwaway project, passed `cargo build` and
`cargo clippy -- -D warnings` on Rust 1.100.1.

**Result: failed, score 0.** One run, so this is a smoke signal.

## Run

- Claude Code 2.1.346. Model `sonnet` (`claude-sonnet-5-5` in the trace), judge
  `sonnet`, no ablation arm.
- Candidate: `e48e609` plus uncommitted work in the tree at run time. SHA-1
  prefixes: `skills/workflow/review.md` `50f163e1`, `skills/lang/rust-axum.md`
  `1967aa76`; both match `bad8ee6`. The command exited 1.

```bash
claude plugin eval . --case 'review-rust-pasted-diff' --model sonnet \
  --judge-model sonnet --ablation none --runs 1 --no-publish --trust-plugin \
  --keep-temp --output-dir <out> --json <out>/result.json --report <out>/report.html
```

The first attempt, from the repository root, never started the model (0 turns,
$0): the CLI refuses a plugin that holds a hard link, and the gitignored cargo
`target/` folders under `examples/calculator-rust-*` hold many. The recorded
run used a copy of the working tree without `.git`, `target/`, `__pycache__/`,
`docs/planning/`, and `evals/results/`.

The plugin was not renamed. The trace lists only the copy as the `oopforge`
plugin, and its `review.md` reads came from the copy, so the installed v1.18.0
did not answer.

| Grader | Result | Judge votes |
|---|---|---|
| findings | fail | FAIL FAIL FAIL |
| format | fail | FAIL FAIL FAIL |

5 turns, 39 seconds, `costUsd` 0.131, `judgeCostUsd` 0.035.

## What the response did

The judge records votes without reasons. This reading of the response is manual.

| Planted defect | In the review |
|---|---|
| Domain framework dependencies | P2, cites the Hard Rules |
| `pub` field | P2, explains the bypass; names no rule |
| No subscriber | P3, says the logs go nowhere; names no rule |
| Controller calls the repository | Not reported as a defect: "fine as a CQRS read path", with a request to say so if intended |

For `format`, the visible miss is the three P3 bullets: none sets a bold request
in its own paragraph.

The session called the `oopforge:review` skill and read
`skills/workflow/review.md`; it opened no other pack file with Read. That skill's "Read before
judging" asks for the Hard Rules in `AGENTS.md`, `oop-discipline.md`, and the
reviewer checklist; none was read. It does not name `skills/lang/rust-axum.md`,
which was not read either, so this run does not show the Rust skill at work.

## Limits

- One run; scores can move between runs.
- Defect 4 is the weakest planted one. `AGENTS.md` states the
  controller-to-repository rule under the layered layout, the domain review
  applies it only to `presentation/` paths, and this diff is hexagonal. The
  hexagonal CQRS reference's query controller holds `CalculationHistory`, a
  port that `HistoryQueryService` implements, not a repository. The grader
  still requires defect 4; the case was not changed after the run.
- The diff also has problems that were not planted, such as `PortError` having
  no public constructor, and the review spent P2 findings on them.
- No baseline arm, so this says nothing about the pack's effect.

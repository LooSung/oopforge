# Rust review eval case — 2026-12-14

`evals/review-rust-pasted-diff/` was run twice, once before and once after one
planted defect was dropped. **Both runs failed with score 0.** Each is a single
run, so this is a smoke signal.

## Run 1 — four planted defects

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

### Run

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

### What the response did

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

### Limits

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

## Run 2 — defect 4 dropped

### Case change

The maintainer approved dropping defect 4: in a hexagonal diff, a controller
reading a repository is not a Hard Rule.

- The diff no longer has `get_loan` or its route, and the `router` call takes
  only the service. The `From<PortError>` impl and the `Arc::clone` that only
  that route needed are gone too.
- `graders/findings.md` lost item 4 and asks for all three defects.
  `graders/format.md` and the prompt's wording are unchanged.

The changed code passed `cargo build` and `cargo clippy -- -D warnings` in the
same throwaway project.

### Run

- Claude Code 2.1.346. Model `sonnet` (`claude-sonnet-5-5` in the trace), judge
  `sonnet`, no ablation arm.
- Candidate: plugin 1.19.0 at `db229a8` plus the uncommitted case change.
  `review.md` and `rust-axum.md` have the same SHA-1 prefixes as in run 1.
- Run from the repository root, which held no hard links by then. The trace
  lists the repository as the `oopforge` plugin. The command exited 1.

```bash
claude plugin eval . --case 'review-rust-pasted-diff' --model sonnet \
  --judge-model sonnet --ablation none --runs 1 --no-publish --trust-plugin \
  --keep-temp --output-dir <out> --json <out>/result.json --report <out>/report.html
```

| Grader | Result | Judge votes |
|---|---|---|
| findings | fail | FAIL FAIL FAIL |
| format | fail | FAIL FAIL FAIL |

5 turns, 54 seconds, `costUsd` 0.158, `judgeCostUsd` 0.045.

### What the response did

This reading is manual, as for run 1.

| Planted defect | In the review |
|---|---|
| Domain framework dependencies | P2 for `sqlx` only. `serde` is not reported; the request says `domain` should keep "serde, thiserror and uuid" |
| `pub` field | P2, explains the bypass; names no rule |
| No subscriber | P3, says internal errors leave "nothing in the logs"; names no rule |

For `format`, a visible miss is the `returned_at` finding, where an unbolded
sentence follows the bold request in the same paragraph. A second candidate:
several bold requests bundle two asks, which may not count as one concrete
request.

### Pack files opened

The session called the `oopforge:review` skill. Its only `Read` was
`skills/workflow/review.md`. **It did not open `skills/lang/rust-axum.md`**, and
it did not open `AGENTS.md`, `oop-discipline.md`, or the reviewer checklist.
The one other call, a `Glob` under the sandbox's `.claude/skills`, found no
directory. The review itself says it did not read the pack docs and judged from
the pasted text.

### Limits

- One run. The case, the plugin version, and the tree differ from run 1, so the
  two runs are not a measure of variance.
- Dropping `get_loan` also removed the only code in the diff that serialized
  `Loan`. Run 1's review tied its `Serialize` finding to that response.
- The unplanted `PortError` problem is still in the diff, and the review spent a
  P2 finding on it.
- No baseline arm, so this says nothing about the pack's effect.

## Control — the Python review case, same day

`claude plugin eval . --case review-pasted-diff --model sonnet --judge-model sonnet --ablation none --runs 1`
on the same tree (Claude Code 2.1.346): score 0.5 — `findings` pass, `format`
fail, 5 turns, `costUsd` 0.101. The November Sonnet run of that case also
scored 0.5 (`evals-2026-11-16.md`). So the `format` miss is not specific to
Rust; the `findings` miss is, and in both Rust runs the review read only
`skills/workflow/review.md`, not the Hard Rules or `lang/rust-axum.md`.

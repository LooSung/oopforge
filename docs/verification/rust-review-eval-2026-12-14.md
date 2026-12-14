# Rust review eval case — 2026-12-14

`evals/review-rust-pasted-diff/` was run twice, once before and once after one
planted defect was dropped. **Both runs failed with score 0.** Each is a single
run, so this is a smoke signal. Run 3, after a change to the review workflow,
ran this case and the Python control twice each; it is at the end.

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

## Run 3 — after the review fix

### Change

`skills/workflow/review.md`, "Read before judging", now:

- says the list applies to every target, a pasted diff included, and that each
  pack file is opened with a file-read tool;
- adds item 4, the language skill that `skills/lang/backend-stack.md` names for
  the diff's stack, when it names one;
- sends a pack file that could not be opened to **Not checked**.

The Report template gained a `Read:` line naming the pack files opened, and
Completion and Prohibited mention it. `commands/review.md` only points to the
skill and is not generated; it did not change. The eval cases did not change.

Two wordings were measured, two runs per case each:

- **A** (`review.md` SHA-1 `9206174f`, 198 lines): `{pack}` is "the parent of
  the `skills/` folder holding this file". That holds for a plugin load only; in
  a link install it points at the harness's own folder, such as `~/.codex`.
- **B**, the final wording (`2a2d76ee`, 199 lines): `{pack}` is the pack root
  as `skills/SKILL.md` defines it under Project vs pack, the plugin root or
  `$OOPFORGE_HOME` / `~/.oopforge`.

### Run

- Claude Code 2.1.346. Model `sonnet`, judge `sonnet`, no ablation arm,
  `--runs 2` per case and wording. Runs 1 and 2 and the control above used
  `--runs 1`.
- Candidate: plugin 1.19.0 at `bf817ba` plus the uncommitted `review.md`
  change. `skills/lang/rust-axum.md` was `1967aa76` for both wordings,
  unchanged from runs 1 and 2.
- Run from the repository root, which held no hard links. Each result lists
  the repository as the only `oopforge` plugin, and every pack `Read` path is
  under it. All four commands exited 1.

```bash
claude plugin eval . --case '<case>' --model sonnet --judge-model sonnet \
  --ablation none --runs 2 --no-publish --trust-plugin --keep-temp \
  --output-dir <out> --json <out>/result.json --report <out>/report.html
```

| Case | Wording · run | findings | format | Score | Turns | `costUsd` | `judgeCostUsd` |
|---|---|---|---|---|---|---|---|
| `review-rust-pasted-diff` | A · 1 | pass (3/3 votes) | fail (0/3) | 0.5 | 12 | 0.244 | 0.036 |
| `review-rust-pasted-diff` | A · 2 | pass (3/3) | fail (0/3) | 0.5 | 11 | 0.228 | 0.035 |
| `review-rust-pasted-diff` | B · 1 | fail (0/3) | fail (0/3) | 0 | 10 | 0.251 | 0.044 |
| `review-rust-pasted-diff` | B · 2 | fail (0/3) | fail (0/3) | 0 | 12 | 0.238 | 0.031 |
| `review-pasted-diff` | A · 1 | pass (3/3) | fail (0/3) | 0.5 | 13 | 0.192 | 0.034 |
| `review-pasted-diff` | A · 2 | pass (3/3) | fail (0/3) | 0.5 | 13 | 0.190 | 0.030 |
| `review-pasted-diff` | B · 1 | pass (3/3) | fail (0/3) | 0.5 | 12 | 0.174 | 0.029 |
| `review-pasted-diff` | B · 2 | pass (3/3) | pass (3/3) | 1 | 12 | 0.192 | 0.035 |

Rust: `findings` passed 2 of 4 (before: 0 of 2), `format` 0 of 4. Python:
`findings` 4 of 4, `format` 1 of 4 (before: 0.5 in one run).

### Pack files opened

Every run called the `oopforge:review` skill, read `skills/workflow/review.md`,
then read `AGENTS.md`, `principles/oop-discipline.md`,
`docs/reference/reviewer-checklist.md`, and `lang/backend-stack.md`. Then:

| Run | Language skill | Other pack files read |
|---|---|---|
| Rust A · 1 | `lang/rust-axum.md` | `antipatterns/anemic-domain.md` |
| Rust A · 2 | `lang/rust-axum.md` | none |
| Rust B · 1 | `lang/rust-axum.md` | none |
| Rust B · 2 | `lang/rust-axum.md` | `antipatterns/anemic-domain.md` |
| Python A · 1, A · 2 | `lang/python-pydantic.md` | `antipatterns/controller-fat.md`, `antipatterns/anemic-domain.md`, `oop/transaction-boundary.md` |
| Python B · 1, B · 2 | `lang/python-pydantic.md` | `antipatterns/controller-fat.md`, `antipatterns/anemic-domain.md` |

Each run also looked for the command's fallback `review.md` under a skills
folder, with one `Glob` or `Read` that found nothing or was denied. In Rust A · 1, A · 2, and B · 2, a `Glob` for
`skills/antipatterns/*.md` in the pack was denied ("don't ask mode" in the
trace), while `Read` on the same folder was allowed; the reviews listed the
unopened antipattern files under **Not checked**. All eight reports carry the
`Read:` line, and each matches the trace.

### What the Rust responses did

This reading is manual, as for runs 1 and 2.

| Planted defect | A · 1 | A · 2 | B · 1 | B · 2 |
|---|---|---|---|---|
| Domain framework dependencies | P1, cites "domain framework imports: 0" | P1, same | P1, same | P1, "framework imports in the domain" and the Rust Axum rule |
| `pub` field | P1, cites "no public setters / no `pub` fields" | P1, "no public setters" | P2, "private fields on every domain struct" | P2, "Rust Axum forbids `pub` fields" |
| No subscriber | P3 bullet, logs "print nothing"; the pack's `init()` in `main` | P2, the `error!` "prints nothing" | P2, logs "print nothing" | P2, the event "goes nowhere" |

Each wording reported all three defects in both runs, and every finding but
the subscriber one named a rule. The subscriber finding named a rule only in
A · 1, yet A · 2 passed without one. The judge records votes without reasons,
so why B failed is not known. All four reviews also raised stack rules from
`lang/rust-axum.md` that runs 1 and 2 did not: the path rejection that bypasses
the JSON error body, and moving the wiring into a library.

For `format`, visible misses: Rust A · 1 and B · 1 write their P3 findings as
bullets or one-line paragraphs with no bold request, and Rust A · 2 and B · 2
have P3 findings with no bold request. These are candidates.

### Limits

- Two runs per case and wording. Judge votes were unanimous in every run, yet
  Rust `findings` went 2/2 and then 0/2 with the same files read, so one pair
  of runs does not separate the wordings.
- The reads are the observable change: 8 of 8 runs opened the Hard Rules and
  the stack's language skill, against 0 of 2 before.
- Rust runs cost more and take more turns than runs 1 and 2 (0.23–0.25 against
  0.13–0.16 `costUsd`; 10–12 against 5 turns); the extra turns are the reads.
- The unplanted `PortError` problem is still in the diff, and three of the four
  Rust reviews spent a P2 on it.
- Only the plugin load path was measured. No run covers a link install or
  another harness.
- No baseline arm, so this says nothing about the pack's effect against no pack.

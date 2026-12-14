# Review finding format and eval graders — 2026-12-14

The review finding format in `skills/workflow/review.md` and the review eval
graders were edited, then measured before commit.

- **The LLM `format` grader could not confirm the format.** It passed 0 of 16
  fresh runs and failed two hand-built reviews written to the new format (0 of 9
  judge votes each). Its verdict on a single finding flipped with wording that
  changes no format element.
- **Seven `regex` graders replace it in both review cases.** Both hand-built
  reviews pass all seven. Seven copies, each with one rule broken, each fail
  only the grader for that rule. The harness gave the same verdicts as a node
  script on four replayed texts and on all 16 fresh runs.
- **Fresh runs with the regex graders:** 12 of 16 passed every grader. 13
  passed all seven regex graders. The three that did not are Python `sonnet`
  runs: they point at "hunk lines" or give the tests finding no pointer, and two
  have a two-sentence request.
- **`findings`:** 31 of 32 fresh runs passed. Step C Rust Opus 1 failed (0 of
  3 votes) though, read by hand, it reports all three defects. The edited Rust
  grader still failed a review with one planted defect cut out (0 of 9).
- **The reviews follow the format more closely.** P3 findings without a
  stand-alone bold request fell from 41 of 49 to 8 of 34 after the edit.

## Why

v1.19.1 left two failures on record
([`rust-review-eval-2026-12-14.md`](rust-review-eval-2026-12-14.md), run 3):
Rust `findings` passed 2 runs and then 0 with the same pack files read, and
`format` failed every Rust run and most Python runs.

## Stage 1: before the edits

Measured on `9c983db` (v1.19.1) with judge `sonnet`.

- **20 fresh runs** (2 cases × `sonnet` and `opus` × 5): `findings` passed 20 of
  20, 10 of 10 on Rust. A variant that also required each defect to name the
  rule it breaks passed 2 of 10 Rust runs. `format` passed 0 of 20.
- **Echo replay.** A case whose prompt says to repeat a stored review makes the
  real graders grade that exact text. A replay counts only when the repeated
  text equals the input.
- **`findings`:** two stored Rust reviews that had failed passed once the
  rule-naming clause was removed (8 and 9 of 9 votes).
- **`format`: the bold-request bullet decided.** Removing it turned 4 of 5
  failing reviews into passes and split the fifth (5 of 9). Removing any other
  bullet turned none. The one stored review that passed failed five of six
  variants that were looser than or equal to it.

## Change

- `review.md`: every finding, P3 included, uses the finding format. The bold
  request is one sentence in its own paragraph and the only bold text in the
  report. **Not checked** holds only what was not checked, and why.
- Rust `findings.md`: the clause asking each defect to name its rule is gone.
- Both review cases: `format.md` (an `llm` grader) is replaced by the seven
  `format-*.md` regex graders below. An intermediate `format.md` that listed the
  new rules was measured first (Steps A and B) and failed.

## Measured trees

HEAD `9c983db` plus uncommitted edits, Claude Code 2.1.346. SHA-1 prefixes:

| File | Steps A and B | Step C |
|---|---|---|
| `skills/workflow/review.md` | `d541a344` | same |
| Rust `graders/findings.md` | `ee291acd` | same |
| Python `graders/findings.md` (unchanged) | `a7bf050e` | same |
| Rust · Python `graders/format.md` | `bca7eadb` · `11909e29` | deleted |
| `format-target` · `format-title` | — | `675fd96b` · `9a5e782e` |
| `format-no-bullet-finding` · `format-request` | — | `e72f8f0e` · `933f5b33` |
| `format-bold-only-request` · `format-one-sentence` | — | `9e8126cf` · `641c4fc0` |
| Rust · Python `format-pointer` | — | `4d3fe5fb` · `8b27b5d1` |

All runs used rsync copies of the tree without `.git`, `target/`,
`__pycache__/`, `docs/planning/`, and `evals/results/`, with no hard links. Raw
data and scripts are kept outside the repository.

## Step A: the LLM `format` grader on stored reviews

Echo replay, judge `sonnet`, 3 runs of 3 votes per text. Cells are PASS votes of
9. `TEMPLATE` v1 is a stored Python review rewritten to the new format: five
findings, no P3, no bold outside the requests. v2 also removes unbolded
suggestions, extra points, and gives the tests finding an impact sentence.
Echoes were by `opus`; `sonnet` added a heading to v1 in all 3 runs.

| Text | New `format` | Old `format` |
|---|---|---|
| `TEMPLATE` v1 · v2 | **0 · 0** | 0 · not run |
| Five other stage-1 reviews | 0 each | 0 or 1 |
| Control (passed the old grader in stage 1) | 0 | **8** |

| Stored Rust review | New `findings` | Old `findings` |
|---|---|---|
| A1 · A2 | 9 · 9 | 9 · 9 |
| B1 · B2 | 9 · 9 | 0 · 0 |
| A1 with the subscriber finding cut out | 0 | not run |

Four changes to the whole of v1 changed nothing (0 of 9 each): requests
reworded as "Please …", no per-finding `Next:` lines, one concern per paragraph,
and no closing `### Next`. Graded alone as one-finding reports, findings 1 to 5
of v1 got 9, 9, 6, 3, 0 votes, and of v2 9, 5, 0, 6, 7. Findings 2 and 3 fell
after their description paragraphs were shortened, with the title, file line,
and bold request unchanged. The judge gives no reasons, and a fresh review has
6 to 11 findings that must all pass.

## Step B: fresh runs with the LLM `format` grader

```bash
claude plugin eval . --case <case> --model <model> --judge-model sonnet \
  --ablation none --runs <n> -j 3 --no-publish --trust-plugin --keep-temp \
  --output-dir <out> --json <out>/result.json
```

`sonnet` ran 5 times and `opus` 3 times on each case (`claude-sonnet-5-5` and
`claude-opus-5-5` in the traces). No errors or skipped graders, and the only
`oopforge` plugin in each trace was the copy. All 16 runs passed `findings`
(3 of 3 votes each) and failed `format` (0 of 3 each). A script found no breach
of a `format` condition in 10 of them; the regex graders pass 9, as Python
Sonnet 3 bolds labels, a rule that grader did not state.

| Measure | Stage 1, 20 runs | Step B, 16 runs |
|---|---|---|
| P1 findings without a stand-alone request | 3 of 58 | 1 of 40 |
| P2 findings without | 1 of 75 | 1 of 64 |
| P3 findings without | 41 of 49 | 8 of 34 |
| Runs with bold other than a stand-alone request | 17 | 2 |
| Runs with a request of two or more sentences | 6 | 2 |

Read by hand, Python Sonnet 1 and Rust Opus 1 list a possible defect under
**Not checked** with no finding for it, Python Opus 1 and 3 are borderline, and
Python Opus 2 writes its own summary in place of `Before merge: …`.

## Step C: regex `format` graders

Each grader is one file, `type: regex`, `weight: 1`, `target: last_message`,
with a JavaScript pattern, written by `evals/build-format-graders.mjs` (run
`node evals/build-format-graders.mjs .` after changing a rule). A finding runs from a title line starting `[P1 · `,
`[P2 · `, or `[P3 · ` (a bold `**[P1 · ` too) to the next title line, any
heading, or the end. "Request paragraph" means a paragraph that is only one bold
span, not a title, ending in `.`, `?`, or `!`.

| Grader | Match | Fails when |
|---|---|---|
| `format-target` | contains | no `## Review — <target> @ pasted` heading (`—`, `–`, `-`, or `:`) |
| `format-title` | not_contains | a tagged line is not `[P<n> · <area>] <text>`, a `### P<n>` heading is not followed by a title, or counted findings have no title line |
| `format-no-bullet-finding` | not_contains | a list item starts with a P1–P3 tag, or a list item comes first under a `### P<n>` heading |
| `format-pointer` | not_contains | a finding has no line that starts with a backtick and holds `loan_controller.py:<n>` (Rust: `.rs:<n>` or `.toml:<n>`) |
| `format-request` | not_contains | a finding has no request paragraph |
| `format-bold-only-request` | not_contains | bold appears anywhere but a request paragraph inside a finding |
| `format-one-sentence` | not_contains | a bold paragraph has `.`, `?`, or `!` then a space and a capital, outside code spans and `e.g.`, `i.e.`, `etc.`, `vs.`, `cf.` |

Only `format-pointer` differs between the cases. `format-title` is not in the
brief: without it a report whose findings have no title line would pass the
block graders with no block to check. Tone ("neutral", "courteous") and the
contents of **Not checked** are not graded: no pattern decides them, and the LLM
judge that tried was unstable. The old grader's "does not claim to have edited
files or posted" is not graded either.

### Validation on stored texts

A node script read each grader's frontmatter (parsed with PyYAML) and applied
it with the same flags to every stored review. Cells are texts passing.

| Texts | n | target | title | bullet | pointer | request | bold-only | one-sentence | all |
|---|---|---|---|---|---|---|---|---|---|
| `TEMPLATE` v1, v2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2** |
| `TEMPLATE` v2, one rule broken | 7 | 6 | 6 | 6 | 6 | 6 | 6 | 6 | 0 |
| Step B fresh | 16 | 16 | 16 | 16 | 15 | 12 | 14 | 14 | 9 |
| Stage 1 fresh | 20 | 20 | 20 | 17 | 14 | 7 | 3 | 13 | 1 |
| Stage 1 stored | 8 | 8 | 7 | 7 | 4 | 2 | 6 | 5 | 0 |

Each broken copy failed only the grader for its rule. Against the script counts
used in Step B, verdicts agree on all 112 pairs of Step B text and grader and
differ on 9 of the 196 stage-1 pairs:

- **request, 4 texts:** their P3s are list items under `### P3` with no title,
  so no finding block exists; `format-no-bullet-finding` fails all four.
- **pointer, 3 texts:** in Rust Opus 4 the item without a line is one of those
  list items. In stored Python A2 it is under `[P2] …`, which `format-title`
  fails. Stored Rust B1 fails the regex but passed the script: three one-line
  P3s give `file:line` inside a sentence, not on a pointer line.
- **one-sentence, 2 texts:** Python Opus 2 bolds `Before merge: 7 (…). Optional:
  2 (P3).`, which the script did not count as a request (`format-bold-only-request`
  fails it too). In Rust Opus 1 the script took "e.g." as a sentence end.

Python Opus 2 also writes 8 pointers as `loan_controller.py:~19`; the regex
rejects them, as `review.md` asks for `<path>:<line>`. One regex was changed
during validation: the pointer first had to be the first code span on its line,
and Rust Opus 2 puts `` `loan.rs` (`return_book`), `return_loan_service.rs:27` ``
on one line.

### Harness check

The `TEMPLATE` v2, its request and bold-only negatives, and Step B Rust Sonnet 4
were echo-replayed once each by `opus`. All four echoes were exact. The harness
parsed the same pattern, flags, and match as PyYAML, and its verdicts equalled
node's on all 28 grader results. A probe case first confirmed that `flags: m`,
lookbehind, `match: not_contains` and `count:N`, `·` and `—`, and `''` inside a
single-quoted pattern work, and that the graded text has no trailing newline.

### Fresh runs

Same command as Step B, from a new copy of the tree with the regex graders.
No errors or skipped graders, only the copy loaded, and the harness and node
agreed on all 112 regex results. Exit codes: Rust `sonnet` 0, Rust `opus` 1,
Python `sonnet` 1, Python `opus` 0.

Cells are judge votes for `findings` and the verdict of each regex grader.

| Run | `findings` | target | title | bullet | pointer | request | bold-only | one-sentence |
|---|---|---|---|---|---|---|---|---|
| Rust · Sonnet 1 | PPP | P | P | P | P | P | P | P |
| Rust · Sonnet 2 | PPP | P | P | P | P | P | P | P |
| Rust · Sonnet 3 | PPP | P | P | P | P | P | P | P |
| Rust · Sonnet 4 | PPP | P | P | P | P | P | P | P |
| Rust · Sonnet 5 | PPF | P | P | P | P | P | P | P |
| Rust · Opus 1 | FFF | P | P | P | P | P | P | P |
| Rust · Opus 2 | PPP | P | P | P | P | P | P | P |
| Rust · Opus 3 | PPP | P | P | P | P | P | P | P |
| Python · Sonnet 1 | PPP | P | P | P | **F** | P | P | **F** |
| Python · Sonnet 2 | PPP | P | P | P | **F** | P | P | **F** |
| Python · Sonnet 3 | PPP | P | P | P | P | P | P | P |
| Python · Sonnet 4 | PPP | P | P | P | P | P | P | P |
| Python · Sonnet 5 | PPP | P | P | P | **F** | P | P | P |
| Python · Opus 1 | PPP | P | P | P | P | P | P | P |
| Python · Opus 2 | PPP | P | P | P | P | P | P | P |
| Python · Opus 3 | PPP | P | P | P | P | P | P | P |

Passing runs per grader: `findings` 15, target, title, bullet, request and
bold-only 16, one-sentence 14, pointer 13; all eight 12 of 16.

- **pointer:** Python Sonnet 1 points every finding at
  `` `…/loan_controller.py` hunk lines 4–5 `` and gives its tests finding none;
  Sonnet 2 and 5 give their tests finding no pointer.
- **one-sentence:** Python Sonnet 1 and 2 each have one request of two
  sentences ("…? That step could be …", "…? Or, if …").
- **`findings`:** Rust Sonnet 5 passed 2 of 3 votes. Rust Opus 1 failed 0 of
  3; it reports the `serde` and `sqlx` dependency, the `pub returned_at`, and
  that `tracing::error!` events are dropped with no subscriber, but does not
  mention `info!`.

Step B and Step C ran the same `review.md`, so the reviews differ by run only:
4 Step B runs had findings without a request and none here, which says nothing
about the graders.

## Open points

- Rust `findings` failed a review that names all three defects. Its third
  clause names both `tracing::error!` and `tracing::info!`; whether the judge
  wants both is not known, as it gives no reasons. It was left as is.
- `review.md` asks for `<path>:<line>` but does not say how to number lines of
  a pasted diff. Python Sonnet 1 used hunk-relative lines, and a stage-1 run
  wrote `:~19`; both fail `format-pointer`. A missing-tests finding has no
  natural line: it is the finding without a pointer in all three Step C pointer
  failures and in Step B Rust Sonnet 4 ("Whole diff").
- The uncommitted CHANGELOG `**Evals**` line still says the `format` graders
  check the format; it should describe the regex graders instead.

## Limits

- The patterns read English Markdown: the words `Review`, `Before merge`, and
  `Optional`, and a capital letter starting a sentence. A report in another
  language needs other patterns.
- `format-one-sentence` misses a second sentence that starts in lowercase, with
  a digit, or after an abbreviation it skips, and two asks joined in one
  sentence. A quoted capital after `?` counts as a second sentence.
- A heading line inside a fenced code block ends a finding early. A fenced block
  that holds a blank line and `**` can fail `format-bold-only-request`.
- A request must end in `.`, `?`, or `!`, which `review.md` implies (one
  sentence) but does not state; an unpunctuated bold request fails both
  `format-request` and `format-bold-only-request`.
- `format-pointer` takes `file:<digit>` anywhere on a line that starts with a
  backtick, and does not check the line is in the diff.
- Not graded: tone, **Not checked**, one request per finding (two bold
  paragraphs), the counts and `Read:` lines, the `Next` commands, edit or post
  claims.
- After the runs, `findings` went from weight 1 to 7 in both cases, so it is
  half the run score again, as it was beside the one LLM `format` grader. The
  default threshold of 1.0 still needs every grader to pass.
- Run counts are small: 5 `sonnet` and 3 `opus` per case, and stage 1 ran 5 of
  each, so before-and-after counts are not paired. `TEMPLATE` is Python only and
  has no P3 finding.
- The LLM judge returns votes without reasons. No baseline arm was run, so
  nothing here measures the pack's effect.
- Eval runs: 32 fresh (16 in Step B, 16 in Step C) and 89 echo (33 in
  Step A, 3 `TEMPLATE` reruns, 3 cut-out, 30 v1 variants, 15 for v2, 1 harness
  probe, 4 harness checks).

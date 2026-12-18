# Harness verification

Harness verification is release evidence, separate from the methodology
experiments under [`../proof/`](../proof/).

When a compatibility baseline is refreshed, its record includes:

- the candidate commit and date;
- Claude Code, Codex CLI, and Antigravity versions;
- positive activation and isolated negative-control results;
- one advisory Craft routing result per harness;
- skipped or failed checks and their release impact.

The v1 baseline is recorded in [`harness-v1.0.0.md`](harness-v1.0.0.md).

[`marketplace-2026-11-19.md`](marketplace-2026-11-19.md) records the Claude
Code plugin marketplace install, update, and removal, plus live root and
activation probes on the installed copies.

[`kotlin-typescript-stacks-2026-11-20.md`](kotlin-typescript-stacks-2026-11-20.md)
records the probes, references, enforcement fixtures, and live routing checks
behind the experimental Kotlin Spring and TypeScript Next.js stacks.

[`nestjs-stack-2026-11-25.md`](nestjs-stack-2026-11-25.md) records the probes,
references, enforcement fixtures, and live routing checks behind the
experimental TypeScript NestJS stack, and the removal of the Next.js stack.

[`long-run-gates-2026-12-02.md`](long-run-gates-2026-12-02.md) records the live
runs behind the Branch step, its opt-out, the standing-order resume, and Craft
routing to the shared-core playbook, each against main's text, and what was
not exercised.

[`crucible-review-2026-12-11.md`](crucible-review-2026-12-11.md) records the
live Crucible runs behind the independent review, the Review Focus in a plan,
and the switch that turns the review off, with a planted defect and what was
not exercised.

[`antigravity-2026-12-11.md`](antigravity-2026-12-11.md) records the first
Antigravity probes. A candidate copy linked at the global skill path was listed
and answered the activation probe, and was not once the link was removed. The
workspace-link runs gave the candidate's answers but are inconclusive about
skill registration, and the first smoke wording failed.

[`rust-axum-stack-2026-12-14.md`](rust-axum-stack-2026-12-14.md) records the
scratch-project probes, the HTTP contract, and the reference checks behind the
experimental Rust Axum stacks.

[`rust-axum-async-ports-2026-12-16.md`](rust-axum-async-ports-2026-12-16.md)
records the sqlx and SQLite probes behind the Rust Axum async port form and
the adapter-owned transaction.

[`rust-axum-slices-2026-12-18.md`](rust-axum-slices-2026-12-18.md) records the
reference workspace's tests, the Clippy `#[expect]` and serde probes, the
advisory check, the tools on two private workspaces, and one live Claude Code
run behind the experimental `rust-axum-slices` stack.

[`rust-review-eval-2026-12-14.md`](rust-review-eval-2026-12-14.md) records the two runs of the Rust review eval case, both of which failed.

[`review-eval-format-2026-12-14.md`](review-eval-format-2026-12-14.md) records the runs behind the review finding format and grader edits: the LLM `format` grader passed none and was replaced by seven regex graders, which 12 of 16 fresh runs passed along with `findings`.

[`evals-2026-11-16.md`](evals-2026-11-16.md) records `claude plugin eval` with and
without the plugin, plus Haiku and Sonnet, for v1.8.0, including the plugin
load-path defect it found.

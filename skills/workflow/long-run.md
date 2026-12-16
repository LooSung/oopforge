---
name: workflow-long-run
description: Rules for a standing order ("keep going in order") and for several sessions the user runs side by side — one bundle per session, one coordinator, one writer per file, background runs, and tracker updates approved once per bundle.
tags: [workflow, continuity]
stability: experimental
---

# Workflow — Long run

Contents: When this applies · Standing order · Parallel sessions · Background runs · Tracker updates · Prohibited

## When this applies

Only when the user said so:

- they authorized working through an ordered plan without stopping (a
  **standing order**), or
- they opened more than one session on the same work.

Otherwise `continuity.md` stands: one session, one decision.

DomainForge starts no sessions and creates no worktrees. The user does; this file
says how each session behaves once they have.

## Standing order

- One session ships one **bundle**: the smallest part of the plan that can be
  verified and documented on its own (for example, one app × one area). The
  bundle replaces "one decision" in the `continuity.md` Session cut.
- When a bundle closes and the context budget there allows, go on to the next
  bundle in the same chat. Cut only at a bundle boundary.
- The standing instructions live in one file in the work dir: who gave the
  order and when, the plan and its order, what needs approval, and what is
  forbidden. The next-session prompt points to that file and stays a few lines.
- On resume, the Resume block proposes the next bundle. Do not re-scope it to
  one decision.
- Stop and wait at approval points the user named (tracker writes, pushes,
  merges) and wherever `gates.md` requires approval. Otherwise proceed without
  a question.
- A question that does not block is collected and asked at the end of the
  bundle.
- Each bundle closes with the `gates.md` Verification and Completion report.
  A red check stops the order until it is fixed or the user accepts the risk.
- The order covers the plan it was given for. A new plan, or a result-changing
  item the plan did not list, needs a new go-ahead.

## Parallel sessions

- One **coordinating** session owns the shared branch, shared documents, and
  the tracker. Start it first; it creates the ticket numbers the others wait
  for.
- Every other session writes only in its own worktree, on its own branch.
- A change to shared code goes on a temporary local branch (`wip/<topic>`) in
  that session's worktree. The coordinator runs the shared checks, cherry-picks
  it onto the shared branch, and removes the temporary branch.
- Sessions hand off through one folder in the work dir: ticket numbers, commits
  to pick, report drafts, surveys, and one status line per session. Each file
  has one writer.
- A read-only survey session may prepare the next bundle while others
  implement. It writes nothing outside the handoff folder.
- Each session uses its own ports.

## Background runs

- Do not edit or commit sources that a background test or mutation script is
  using.
- Do not run timing-sensitive tests beside a heavy build, yours or another
  session's.

## Tracker updates

- Collect a bundle's status changes, checkbox ticks, and result comments, and
  show them once for approval at the end of the bundle.
- Tick only what was actually done. If the work went differently, rewrite the
  item to match, then tick.
- An unfinished item moves to a follow-up issue linked from the card. Write it
  with `jira-card.md` in its own turn.

## Prohibited

- **No inferred standing order** — "continue" resumes one session; it does not
  authorize the rest of the plan. The user states the order and the file
  records it.
- **No push, merge, or tracker write** past an approval point the user named.
- **No second writer** for one file, branch, or worktree.
- **No result marked done** that was not run in this bundle.

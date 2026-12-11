# Antigravity Setup

OOPforge supports Antigravity through the global skill entry point at
`skills/SKILL.md`. This is the canonical path in the
[support scope](../reference/support-scope.md). The Antigravity app and the
`agy` CLI read the same configuration under `~/.gemini/config/`.

Antigravity installs **skills only** — not Claude Code `commands/`. Call
OOPforge by name in the prompt, as on Codex.

## Install

```bash
bash -c "$(curl -fsSL https://raw.githubusercontent.com/LooSung/oopforge/main/scripts/setup/bootstrap.sh)"
```

Start a new Antigravity session. Check the pack and installed links:

```bash
~/.oopforge/scripts/setup/doctor.sh
```

`doctor.sh` does not execute Craft.

Installed path:

- `~/.gemini/config/skills/oopforge`

Because this path is a symlink to `~/.oopforge/skills`, Antigravity sees
`~/.gemini/config/skills/oopforge/SKILL.md` and the workflow and topic files
beside it. Antigravity puts only a skill's name and description into context
until the skill is used.

`install.sh` creates the link when `~/.gemini/config` exists. Set
`INSTALL_ANTIGRAVITY=1` to create it on a machine where that directory is
missing.

## Run OOPforge commands on Antigravity

Start Antigravity **from your target project**, not from `~/.oopforge`, so
that paths like `docs/foo.md` resolve in your app repository. When you are
maintaining OOPforge itself, the OOPforge repository is the work target.

```text
Use OOPforge craft: Start Discovery for the library loan domain. No code yet.
Use OOPforge craft: Implement borrow-book in python-fastapi
Use OOPforge refactor: Improve imported billing structure without changing behavior
Use OOPforge consult: Review billing boundaries without changing files
Use OOPforge test: Run the smallest useful tests for the borrow-book rule
Use OOPforge review: Review the current branch
Use OOPforge jira: Write one work card for borrow-book. Do not edit files.
```

One-shot (non-interactive):

```bash
agy -p "Use OOPforge craft: Add a single Email value object"
```

Maintainers can run an authenticated check with:

```bash
./scripts/ci/harness-smoke.sh live antigravity
```

It links a temporary copy of the candidate skills, with a run-specific marker
line appended, into a scratch workspace's `.agents/skills/oopforge`, and asks
for the Test route.

- A pass shows that the candidate's text reached the model with that link
  present: only the copy defines the marker line.
- A pass does not show that Antigravity registered the folder as a skill, and
  the check does not use the global `~/.gemini/config/skills/oopforge` link.
- Its negative control shows little on its own: the same not-loaded clause
  produced `OOPFORGE_NOT_LOADED` in one recorded run with the link present.
- It has not been run on a machine with OOPforge linked under
  `~/.gemini/config/skills`.

It uses the maintainer's existing Antigravity login; the repository does not
require provider secrets.

## Update After Pull

```bash
cd ~/.oopforge && git pull && ./scripts/setup/install.sh update
```

The link follows the pull. Start a new Antigravity session afterwards.

## Limitations

- **Probed with the activation probe only** — on `agy` 1.5.28 a copy of the
  skills linked at `~/.gemini/config/skills/oopforge` was listed by `agy` and
  answered the activation probe, and was neither listed nor answering once the
  link was removed
  ([record](../verification/antigravity-2026-12-11.md)). No real workflow
  request has run on Antigravity, and the Antigravity app has not been
  exercised.
- **Global link only** — a project `.agents/skills/oopforge` link is not a
  documented path. Runs through one gave the candidate's answers, but they do
  not show that Antigravity registered the folder as a skill.
- **No Antigravity plugin** — OOPforge ships no Antigravity plugin manifest and
  is not in an Antigravity marketplace.

## Related

- [Claude Code setup](./claude-code.md) — slash commands for Craft, Refactor, Consult, and Test
- [Codex setup](./codex.md) (Codex skill entry point and slash-like prompts)

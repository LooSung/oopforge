# Antigravity Setup

DomainForge supports Antigravity through the global skill entry point at
`skills/SKILL.md`. This is the canonical path in the
[support scope](../reference/support-scope.md). The Antigravity app and the
`agy` CLI read the same configuration under `~/.gemini/config/`.

Antigravity installs **skills only** — not Claude Code `commands/`. Call
DomainForge by name in the prompt, as on Codex.

## Install

```bash
bash -c "$(curl -fsSL https://raw.githubusercontent.com/LooSung/domainforge/main/scripts/setup/bootstrap.sh)"
```

Start a new Antigravity session. Check the pack and installed links:

```bash
~/.domainforge/scripts/setup/doctor.sh
```

`doctor.sh` does not execute Craft.

Installed path:

- `~/.gemini/config/skills/domainforge`

Because this path is a symlink to `~/.domainforge/skills`, Antigravity sees
`~/.gemini/config/skills/domainforge/SKILL.md` and the workflow and topic files
beside it. Antigravity puts only a skill's name and description into context
until the skill is used.

`install.sh` creates the link when `~/.gemini/config` exists. Set
`INSTALL_ANTIGRAVITY=1` to create it on a machine where that directory is
missing.

## Run DomainForge commands on Antigravity

Start Antigravity **from your target project**, not from `~/.domainforge`, so
that paths like `docs/foo.md` resolve in your app repository. When you are
maintaining DomainForge itself, the DomainForge repository is the work target.

```text
Use DomainForge craft: Start Discovery for the library loan domain. No code yet.
Use DomainForge craft: Implement borrow-book in python-fastapi
Use DomainForge refactor: Improve imported billing structure without changing behavior
Use DomainForge consult: Review billing boundaries without changing files
Use DomainForge test: Run the smallest useful tests for the borrow-book rule
Use DomainForge review: Review the current branch
Use DomainForge jira: Write one work card for borrow-book. Do not edit files.
```

One-shot (non-interactive):

```bash
agy -p "Use DomainForge craft: Add a single Email value object"
```

Maintainers can run an authenticated check with:

```bash
./scripts/ci/harness-smoke.sh live antigravity
```

It links a temporary copy of the candidate skills, with a run-specific marker
line appended, into a scratch workspace's `.agents/skills/domainforge`, and asks
for the Test route. It does not use the global link; the
[support scope](../reference/support-scope.md) says what a pass does and does
not show. It uses the maintainer's existing Antigravity login; the repository
does not require provider secrets.

## Update After Pull

```bash
cd ~/.domainforge && git pull && ./scripts/setup/install.sh update
```

The link follows the pull. Start a new Antigravity session afterwards.

## Limitations

- **Probed with the activation probe only** — see the
  [support scope](../reference/support-scope.md) for what ran. No real workflow
  request has run on Antigravity, and the Antigravity app has not been
  exercised.
- **Global link only** — a project `.agents/skills/domainforge` link is not a
  documented path.
- **No Antigravity plugin** — DomainForge ships no Antigravity plugin manifest and
  is not in an Antigravity marketplace.

## Related

- [Claude Code setup](./claude-code.md) — slash commands for Craft, Refactor, Consult, and Test
- [Codex setup](./codex.md) (Codex skill entry point and slash-like prompts)

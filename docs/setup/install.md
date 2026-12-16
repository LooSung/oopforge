# Install, update, and remove DomainForge

## Latest `main`

```bash
bash -c "$(curl -fsSL https://raw.githubusercontent.com/LooSung/domainforge/main/scripts/setup/bootstrap.sh)"
```

The bootstrap clones or updates `~/.domainforge` and installs detected Claude Code,
Codex, and Antigravity links.

## Claude Code plugin marketplace (experimental)

```text
/plugin marketplace add LooSung/domainforge
/plugin install domainforge@forge
```

Read permission, update, and removal:
[Claude Code setup](claude-code.md#plugin-marketplace-experimental).

## A pinned release

```bash
git clone https://github.com/LooSung/domainforge ~/.domainforge
cd ~/.domainforge
git checkout v1.24.0
chmod +x scripts/setup/*.sh
./scripts/setup/install.sh
./scripts/setup/doctor.sh
```

## Install targets

| Harness | Installed or registered path |
|---|---|
| **Claude Code** | `~/.claude/skills/domainforge` and `~/.claude/commands/domainforge` |
| **Codex CLI** | `~/.codex/skills/domainforge` |
| **Antigravity** | `~/.gemini/config/skills/domainforge` |

`install.sh` only creates a harness's links when its config directory exists:
`~/.claude`, `~/.codex`, or `~/.gemini/config`. Set `INSTALL_CLAUDE=1`,
`INSTALL_CODEX=1`, or `INSTALL_ANTIGRAVITY=1` to create a missing target
explicitly.

## Update

A GitHub Release does not update an existing clone. Pull the pack, refresh the
link targets, and restart the agent:

```bash
cd ~/.domainforge && git pull && ./scripts/setup/install.sh update
```

That command is for a `main`-tracking clone. A release-pinned clone must
`git fetch --tags`, check out the chosen newer tag, and then run
`./scripts/setup/install.sh update`.

## Upgrade from OOPforge 1.x

DomainForge 2.0.0 is OOPforge renamed. The old name is gone: `/oopforge:*`,
`~/.oopforge`, the `oopforge` links, and the `OOPFORGE_*` variables no longer
work, and `install.sh update` does not touch them. Remove the old links and
clone first, then install DomainForge. If `~/.oopforge` was already pulled to
2.0.0, its `uninstall.sh` no longer knows the old links, so remove them by name:

```bash
for p in ~/.claude/skills/oopforge ~/.claude/commands/oopforge \
  ~/.codex/skills/oopforge ~/.gemini/config/skills/oopforge; do
  [ -L "$p" ] && rm "$p"
done
rm -rf ~/.oopforge
bash -c "$(curl -fsSL https://raw.githubusercontent.com/LooSung/domainforge/main/scripts/setup/bootstrap.sh)"
```

- Claude Code plugin install: `/plugin uninstall oopforge@forge`,
  `claude plugin marketplace update forge`, then
  `/plugin install domainforge@forge`.
- Rename `OOPFORGE_HOME`, `OOPFORGE_REPO_URL`, and `OOPFORGE_BRANCH` to
  `DOMAINFORGE_*`.
- The domain review workflow: copy the new
  [`templates/github/domainforge-domain-review.yml`](../../templates/github/domainforge-domain-review.yml);
  its input is `domainforge_ref`, and `uses:` must name `LooSung/domainforge`.
- With FuseForge, update it to 0.18.0 or later; older FuseForge looks for
  `~/.oopforge`.

## Verify and troubleshoot

Run these commands from `~/.domainforge`:

```bash
./scripts/setup/doctor.sh              # pack structure and installed links
./scripts/setup/install.sh --dry-run   # planned link changes
./scripts/setup/install.sh --force     # replace conflicting symlinks
./scripts/ci/smoke-test.sh             # isolated install lifecycle
```

`doctor.sh` validates the pack and available symlinks. A successful result does
not prove that a running agent loaded Craft. If it warns that your chosen
harness's link is missing, run `INSTALL_CLAUDE=1 ~/.domainforge/scripts/setup/install.sh`
or the Codex or Antigravity equivalent. Verify activation with the entry point documented in
the relevant harness guide: [Claude Code](claude-code.md) · [Codex](codex.md) ·
[Antigravity](antigravity.md).

## Remove

```bash
./scripts/setup/uninstall.sh
```

This removes only DomainForge-managed Claude, Codex, and Antigravity links. It
keeps `~/.domainforge`; remove it manually if you want a complete uninstall.

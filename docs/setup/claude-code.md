# Claude Code Setup

DomainForge supports Claude Code through the symlink-installed skill and the
`/domainforge:craft`, `/domainforge:refactor`, `/domainforge:consult`,
`/domainforge:test`, `/domainforge:review`, and `/domainforge:jira` commands defined in the [support scope](../reference/support-scope.md).

## Install

```bash
bash -c "$(curl -fsSL https://raw.githubusercontent.com/LooSung/domainforge/main/scripts/setup/bootstrap.sh)"
```

Restart Claude Code. Check the pack and installed links:

```bash
~/.domainforge/scripts/setup/doctor.sh
```

`doctor.sh` does not execute a workflow. To verify activation, start Claude Code
from the backend project and confirm that the commands are registered:

```text
/domainforge:craft Advise only: which path fits adding one Email value object? Do not edit files.
/domainforge:refactor Improve the billing module structure while preserving its API and behavior.
/domainforge:consult Review the billing boundaries without changing files.
/domainforge:test Run the smallest useful tests for the billing approval rule.
/domainforge:review Review the current branch
/domainforge:jira Write one work card for the billing approval rule. Do not edit files.
```

Maintainers can run the authenticated positive/negative check with:

```bash
./scripts/ci/harness-smoke.sh live claude
```

This optional local check uses the maintainer's existing Claude authentication;
the repository does not require provider secrets. It loads a self-contained
temporary candidate plugin and does not change global configuration. After
installing a release, set `DOMAINFORGE_INSTALLED_SMOKE=1` to require the real skill
and command symlinks during the same check.

Installed paths:

- `~/.claude/skills/domainforge`
- `~/.claude/commands/domainforge`

If you are maintaining DomainForge itself, start from the DomainForge repository and
treat that repository as the work target.

## Plugin marketplace (experimental)

Instead of the symlink install, add the `forge` catalog and install the plugin:

```text
/plugin marketplace add LooSung/domainforge
/plugin install domainforge@forge
```

If `forge` is already added from Compforge or FuseForge, skip the first line;
one catalog lists all three packs. `doctor.sh` comes with the script install,
not the plugin.

The slash commands carry their main workflow, so they start without reading
plugin files; supporting skills and documents are read on demand.

Plugin files live in `~/.claude/plugins/cache/`, outside your project, so
Claude Code asks before reading them. Approve the prompt when it appears, or
add this rule to `~/.claude/settings.json` (required for `claude -p`):

```json
{ "permissions": { "allow": ["Read(~/.claude/plugins/cache/forge/**)"] } }
```

Update with `claude plugin marketplace update forge` and
`claude plugin update domainforge@forge`; remove with
`claude plugin uninstall domainforge@forge`. The plugin registers the same
`/domainforge:*` commands as the symlink install, so use one path, not both.
Evidence and limits:
[marketplace-2026-11-19](../verification/marketplace-2026-11-19.md).

## Slash commands

```text
/domainforge:craft Start Discovery for the library loan domain. No code yet.
/domainforge:craft Implement borrow-book in java-spring
/domainforge:refactor Improve imported billing structure without changing behavior
/domainforge:consult Compare two payment designs without changing files
/domainforge:test Strengthen unit tests for the borrow-book invariants
/domainforge:review Review PR 42
/domainforge:jira Write one work card for borrow-book. Do not edit files.
```

**First time?** Follow the [library loan walkthrough](../guides/library-loan/README.md) step by step.
Localized index: [KO](../guides/library-loan/README.ko.md)

## Update after pull

```bash
cd ~/.domainforge && git pull && ./scripts/setup/install.sh update
```

Skill content updates immediately via symlinks; re-run `scripts/setup/install.sh update` when new link targets are added.

## Reference example

```text
Use examples/calculator-java-hexagonal as the structural reference for the calculate use case.
```

## Related

- [Codex setup](./codex.md) (Codex skill entry point and slash-like prompts)
- [Antigravity setup](./antigravity.md) (global skill link)

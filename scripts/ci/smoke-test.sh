#!/usr/bin/env bash
#
# DomainForge smoke test — install and doctor in an isolated HOME.

set -euo pipefail

PACK_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SETUP_DIR="$PACK_DIR/scripts/setup"
TMP_HOME="$(mktemp -d)"
trap 'rm -rf "$TMP_HOME"' EXIT

cyan() { printf "\033[36m%s\033[0m\n" "$*"; }
green() { printf "\033[32m%s\033[0m\n" "$*"; }

cyan "==> DomainForge smoke test"
cyan "HOME=$TMP_HOME"

ZERO_HOME="$TMP_HOME/zero"
mkdir -p "$ZERO_HOME"
HOME="$ZERO_HOME" INSTALL_CLAUDE=0 INSTALL_CODEX=0 INSTALL_ANTIGRAVITY=0 "$SETUP_DIR/install.sh"
test ! -e "$ZERO_HOME/.claude/skills/domainforge"
test ! -e "$ZERO_HOME/.codex/skills/domainforge"
test ! -e "$ZERO_HOME/.gemini/config/skills/domainforge"
if HOME="$ZERO_HOME" INSTALL_CLAUDE=yes "$SETUP_DIR/install.sh" --dry-run; then
  printf "FAIL invalid INSTALL_CLAUDE value was accepted\n" >&2
  exit 1
fi

CODEX_HOME="$TMP_HOME/codex-one"
mkdir -p "$CODEX_HOME"
HOME="$CODEX_HOME" INSTALL_CLAUDE=0 INSTALL_CODEX=1 "$SETUP_DIR/install.sh"
test -L "$CODEX_HOME/.codex/skills/domainforge"
test ! -e "$CODEX_HOME/.claude/skills/domainforge"
if HOME="$ZERO_HOME" INSTALL_CODEX=yes "$SETUP_DIR/install.sh" --dry-run; then
  printf "FAIL invalid INSTALL_CODEX value was accepted\n" >&2
  exit 1
fi

ANTIGRAVITY_HOME="$TMP_HOME/antigravity-one"
mkdir -p "$ANTIGRAVITY_HOME"
HOME="$ANTIGRAVITY_HOME" INSTALL_CLAUDE=0 INSTALL_CODEX=0 INSTALL_ANTIGRAVITY=1 "$SETUP_DIR/install.sh"
test -L "$ANTIGRAVITY_HOME/.gemini/config/skills/domainforge"
test ! -e "$ANTIGRAVITY_HOME/.codex/skills/domainforge"
if HOME="$ZERO_HOME" INSTALL_ANTIGRAVITY=yes "$SETUP_DIR/install.sh" --dry-run; then
  printf "FAIL invalid INSTALL_ANTIGRAVITY value was accepted\n" >&2
  exit 1
fi

export HOME="$TMP_HOME"
export INSTALL_CLAUDE=1

mkdir -p "$HOME/.claude" "$HOME/.codex" "$HOME/.gemini/config"

"$SETUP_DIR/install.sh"
"$SETUP_DIR/doctor.sh"

test -L "$HOME/.claude/skills/domainforge"
test -L "$HOME/.claude/commands/domainforge"
test -L "$HOME/.codex/skills/domainforge"
test -f "$HOME/.codex/skills/domainforge/SKILL.md"
test -L "$HOME/.gemini/config/skills/domainforge"
test -f "$HOME/.gemini/config/skills/domainforge/SKILL.md"

actual_skills="$(readlink "$HOME/.claude/skills/domainforge")"
if [ "$actual_skills" != "$PACK_DIR/skills" ]; then
  printf "FAIL skills link: %s (expected %s)\n" "$actual_skills" "$PACK_DIR/skills" >&2
  exit 1
fi

cyan "==> scripts/setup/install.sh update"
"$SETUP_DIR/install.sh" update

test -L "$HOME/.claude/skills/domainforge"
test -f "$HOME/.codex/skills/domainforge/SKILL.md"
test -f "$HOME/.gemini/config/skills/domainforge/SKILL.md"

cyan "==> scripts/setup/uninstall.sh"
"$SETUP_DIR/uninstall.sh"

test ! -e "$HOME/.claude/skills/domainforge"
test ! -e "$HOME/.claude/commands/domainforge"
test ! -e "$HOME/.codex/skills/domainforge"
test ! -e "$HOME/.gemini/config/skills/domainforge"

cyan "==> preserve unrelated symlink"
mkdir -p "$HOME/other-skills" "$HOME/.codex/skills"
ln -s "$HOME/other-skills" "$HOME/.codex/skills/domainforge"
"$SETUP_DIR/uninstall.sh"
test -L "$HOME/.codex/skills/domainforge"
test "$(readlink "$HOME/.codex/skills/domainforge")" = "$HOME/other-skills"

green "==> Smoke test passed"

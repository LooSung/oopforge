#!/usr/bin/env bash
#
# DomainForge doctor
# Validates local pack structure and installed symlinks.

set -euo pipefail

SETUP_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=scripts/setup/lib/common.sh
source "$SETUP_DIR/lib/common.sh"

PACK_DIR="$(domainforge_pack_dir "$SETUP_DIR")"
FAILED=0

ok() { green "OK $*"; }
warn() { yellow "WARN $*"; }
fail() { red "FAIL $*"; FAILED=1; }

check_file() {
  local path="$1"
  if [ -f "$PACK_DIR/$path" ]; then
    ok "$path"
  else
    fail "missing file: $path"
  fi
}

check_dir() {
  local path="$1"
  if [ -d "$PACK_DIR/$path" ]; then
    ok "$path/"
  else
    fail "missing directory: $path/"
  fi
}

check_link() {
  local label="$1"
  local dst="$2"
  local expected="$3"

  if [ ! -e "$(dirname "$dst")" ]; then
    warn "$label config directory missing: $(dirname "$dst")"
    return
  fi

  if [ ! -L "$dst" ]; then
    warn "$label link missing: $dst"
    return
  fi

  local actual
  actual="$(readlink "$dst")"

  if [ "$actual" = "$expected" ]; then
    ok "$label link: $dst -> $actual"
  else
    fail "$label link target mismatch: $dst -> $actual (expected: $expected)"
  fi
}

check_command() {
  local command_name="$1"
  if command -v "$command_name" >/dev/null 2>&1; then
    ok "$command_name found: $(command -v "$command_name")"
  else
    warn "$command_name not found"
  fi
}

cyan "==> DomainForge doctor"

cyan "--- Pack structure"
check_dir "skills"
check_dir "skills/workflow"
check_dir "skills/oop"
check_dir "skills/lang"
check_dir "skills/skeleton"
check_dir "commands"
check_dir ".claude-plugin"
check_dir ".codex-plugin"
check_dir "scripts/setup"
check_dir "scripts/ci"
check_file "scripts/setup/bootstrap.sh"
check_file "scripts/setup/install.sh"
check_file "scripts/setup/uninstall.sh"
check_file "scripts/setup/doctor.sh"
check_file "scripts/setup/lib/common.sh"
check_file "scripts/ci/lint-skills.sh"
check_file "scripts/ci/smoke-test.sh"
check_file "skills/SKILL.md"
check_file ".claude-plugin/plugin.json"
check_file ".codex-plugin/plugin.json"

cyan "--- Harness commands"
check_command "claude"
check_command "codex"
check_command "agy"

cyan "--- Installed links"
check_link "Claude skills" "$HOME/.claude/skills/domainforge" "$PACK_DIR/skills"
check_link "Claude commands" "$HOME/.claude/commands/domainforge" "$PACK_DIR/commands"
check_link "Codex skills" "$HOME/.codex/skills/domainforge" "$PACK_DIR/skills"
check_link "Antigravity skills" "$HOME/.gemini/config/skills/domainforge" "$PACK_DIR/skills"

if [ "$FAILED" -eq 0 ]; then
  green "==> doctor complete: no critical issues"
else
  red "==> doctor failed: review FAIL items above"
  exit 1
fi

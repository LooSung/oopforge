"""Adapter: reuse scripts/ci/archlint.py on a git ref via a detached worktree.

Layered checks run only when controller/ or router/ folders exist. CQRS
checks run only when command/query service files exist. Slices checks run only
when a Cargo.toml declares `[workspace.metadata.domainforge]` (never without
tomllib, Python < 3.11). Hexagonal trees without those signals are skipped so
ports-and-adapters layout is not scored as a flat-package miss.

A finding's subject is its path, rule, and the rest of the message (the crate,
function, or reason it names), so a second violation in one file is new. A
trailing `(..)` detail, the TOML decoder's position in an S0 message, is left
out: it moves when lines shift, and the broken file is the same finding.
"""
from __future__ import annotations

import os
import re
import shutil
import subprocess
import sys
import tempfile
from typing import List

from .model import (
    ARCHLINT_COMMAND_RETURNS_READ,
    ARCHLINT_CONTROLLER_REPOSITORY,
    ARCHLINT_DB_VISIBILITY,
    ARCHLINT_DOMAIN_DEPENDENCY,
    ARCHLINT_FEATURE_DEPENDENCY,
    ARCHLINT_FLAT_PACKAGE,
    ARCHLINT_LAYER_MISPLACED,
    ARCHLINT_QUERY_MUTATION,
    ARCHLINT_SLICES_CONFIG,
    ARCHLINT_SQL_OUTSIDE_DB,
    CodeLocation,
    LineRange,
    RuleCatalog,
    SCOPE_FILE,
    Violation,
)

_CI_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if _CI_DIR not in sys.path:
    sys.path.insert(0, _CI_DIR)

import archlint  # noqa: E402
import archlint_slices  # noqa: E402

_RULES = (
    ("L1 flat-package", ARCHLINT_FLAT_PACKAGE),
    ("L1 misplaced", ARCHLINT_LAYER_MISPLACED),
    ("L2 controller->repository", ARCHLINT_CONTROLLER_REPOSITORY),
    ("L2 router->repository", ARCHLINT_CONTROLLER_REPOSITORY),
    ("C1 query-mutation", ARCHLINT_QUERY_MUTATION),
    ("C2 command-returns-read", ARCHLINT_COMMAND_RETURNS_READ),
    ("C2 command-implicit-return", ARCHLINT_COMMAND_RETURNS_READ),
    ("S0 config", ARCHLINT_SLICES_CONFIG),
    ("S1 feature-dependency", ARCHLINT_FEATURE_DEPENDENCY),
    ("S2 domain-dependency", ARCHLINT_DOMAIN_DEPENDENCY),
    ("S3 db-visibility", ARCHLINT_DB_VISIBILITY),
    ("S4 sql-outside-db", ARCHLINT_SQL_OUTSIDE_DB),
)
_DETAIL = re.compile(r" \(.*\)$")
_CQRS_SUFFIXES = (
    "CommandService.java", "CommandService.kt", "CommandService.ts", "command_service.py",
    "QueryService.java", "QueryService.kt", "QueryService.ts", "query_service.py",
    "command_service.rs", "query_service.rs",
)


def _walk(root: str, catalog: RuleCatalog):
    for dirpath, dirnames, filenames in os.walk(root):
        rel = os.path.relpath(dirpath, root).replace("\\", "/")
        if rel != "." and catalog.excludes(rel + "/"):
            dirnames[:] = []
            continue
        yield dirpath, dirnames, filenames


def _declares_slices(dirpath: str, filenames: List[str]) -> bool:
    if "Cargo.toml" not in filenames:
        return False
    with open(os.path.join(dirpath, "Cargo.toml"), encoding="utf-8", errors="replace") as fh:
        return archlint_slices.declares(fh.read())


def select_modes(root: str, catalog: RuleCatalog) -> List[str]:
    found = set()
    for dirpath, dirnames, filenames in _walk(root, catalog):
        if "controller" in dirnames or "router" in dirnames:
            found.add("layered")
        if any(name.endswith(_CQRS_SUFFIXES) for name in filenames):
            found.add("cqrs")
        if _declares_slices(dirpath, filenames):
            found.add("slices")
    return [mode for mode in ("layered", "cqrs", "slices") if mode in found]


def _rule_for(message: str) -> str | None:
    for prefix, rule_id in _RULES:
        if message.startswith(prefix + ":"):
            return rule_id
    return None


def _path_for(message: str) -> str:
    rest = message.split(": ", 1)[1]
    return rest.split(" ", 1)[0].split("::", 1)[0]


def parse_messages(messages: List[str], catalog: RuleCatalog) -> List[Violation]:
    out: List[Violation] = []
    for message in messages:
        rule_id = _rule_for(message)
        if rule_id is None or not catalog.is_enabled(rule_id):
            continue
        path = _path_for(message)
        if catalog.excludes(path):
            continue
        out.append(Violation(
            rule_id,
            CodeLocation(path, LineRange(1, 1)),
            subject_key=f"{path}::{rule_id}::{_DETAIL.sub('', message.split(': ', 1)[1])}",
            message=message,
            scope=SCOPE_FILE,
        ))
    return out


def _lint_root(root: str, catalog: RuleCatalog) -> List[str]:
    messages: List[str] = []
    for mode in select_modes(root, catalog):
        messages.extend(archlint.lint(mode, root))
    return messages


def _git(args: List[str], root: str) -> bool:
    try:
        subprocess.run(
            ["git", *args], cwd=root, check=True,
            capture_output=True, text=True,
        )
        return True
    except (subprocess.CalledProcessError, FileNotFoundError):
        return False


def scan_tree(root: str, ref: str, catalog: RuleCatalog) -> List[Violation]:
    tmp = tempfile.mkdtemp(prefix="domainforge-archlint-")
    try:
        if not _git(["worktree", "add", "--detach", tmp, ref], root):
            return []
        return parse_messages(_lint_root(tmp, catalog), catalog)
    finally:
        _git(["worktree", "remove", "--force", tmp], root)
        shutil.rmtree(tmp, ignore_errors=True)

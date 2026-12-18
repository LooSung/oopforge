"""Adapter: which Rust files of a review sit in a rust-axum-slices workspace.

main.py reads, at each ref, the Cargo.toml of every ancestor folder of a changed
`.rs` file (`collect`). A `.rs` file belongs to the nearest of those folders
whose Cargo.toml holds a valid `[workspace.metadata.domainforge]` table, read by
`archlint_slices.config`. Inside one, the table alone decides the domain: a file
under a listed domain crate's `src/` is a domain file, and a `/domain/` folder
anywhere else is not. A table with a key or type problem (S0), every other
language, and Rust outside a workspace keep the default reading. A listed path
without a Cargo.toml or under two roles, and a member Cargo.toml that is not
TOML, are S0 in archlint only, and the review still reads the table.
`domain_allow` names come back in code form (`async-trait` -> `async_trait`).
Without tomllib (Python < 3.11) no workspace is read. Pure stdlib.
"""
from __future__ import annotations

import os
import posixpath
import sys
from typing import Callable, Dict, FrozenSet, Iterable, List, Optional

_CI_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if _CI_DIR not in sys.path:
    sys.path.insert(0, _CI_DIR)

import archlint_slices  # noqa: E402


def _clean(path: str) -> str:
    return posixpath.normpath(path.replace("\\", "/").lstrip("/"))


def manifest_paths(paths: Iterable[str]) -> List[str]:
    """Cargo.toml in every ancestor folder of each `.rs` path, nearest first, each once."""
    found: Dict[str, None] = {}
    for path in paths:
        if path.endswith(".rs"):
            parts = _clean(path).split("/")[:-1]
            for depth in range(len(parts), -1, -1):
                found.setdefault("/".join(parts[:depth] + ["Cargo.toml"]), None)
    return list(found)


def collect(paths: Iterable[str], read: Callable[[str], Optional[str]]) -> Dict[str, str]:
    """Cargo.toml texts for manifest_paths(paths); read returns None for an absent file."""
    texts = {path: read(path) for path in manifest_paths(paths)}
    return {path: text for path, text in texts.items() if text is not None}


class SlicesWorkspaces:
    """The valid slices tables among {Cargo.toml path: text} of one ref."""

    def __init__(self, manifests: Dict[str, str]):
        tables = {posixpath.dirname(_clean(path)): archlint_slices.config(text) for path, text in manifests.items()}
        self._tables = {folder: table for folder, table in tables.items() if table}

    def _nearest(self, path: str) -> Optional[str]:
        if not path.endswith(".rs"):
            return None
        path = _clean(path)
        folders = [folder for folder in self._tables if folder == "" or path.startswith(folder + "/")]
        return max(folders, key=len, default=None)

    def contains(self, path: str) -> bool:
        return self._nearest(path) is not None

    def is_domain(self, path: str) -> bool:
        folder = self._nearest(path)
        if folder is None:
            return False
        sources = [_clean(posixpath.join(folder, crate, "src")) + "/" for crate in self._tables[folder]["domain"]]
        return any(_clean(path).startswith(source) for source in sources)

    def domain_allow(self, path: str) -> FrozenSet[str]:
        folder = self._nearest(path)
        if folder is None:
            return frozenset()
        return frozenset(crate.replace("-", "_") for crate in self._tables[folder]["domain_allow"])

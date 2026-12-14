"""Rust patterns for the per-file review detectors.

A test-only file (`tests.rs`, `*_test(s).rs`, inner `#![cfg(test)]`) is not
scanned. Every check reads `code_only` text: comments, strings, char literals, and
`#[cfg(test)] mod ... { }` blocks are blanked first, so a test module that
uses tokio or builds a fake is not reported.

A framework dependency is any root path into a listed crate, not only a `use`
line: `#[derive(serde::Serialize)]` and `#[tokio::main]` count. `tracing` is
listed because logging is infrastructure; the domain crate may depend on
`thiserror` and `uuid` only.

A public field is a `pub` named field (`pub name: Type`) or a `pub` tuple field
(`struct Money(pub i64)`, reported as `Money.0`). `pub(crate)`, `pub(super)`,
and `pub(in path)` are not public.
"""
from __future__ import annotations

import os
import re
import sys
from typing import Dict

_CI_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if _CI_DIR not in sys.path:
    sys.path.insert(0, _CI_DIR)

from archlint_rust import code_only, is_test_file, matching  # noqa: E402
from .source_text import line_of  # noqa: E402

EXTENSIONS = (".rs",)

FRAMEWORK_IMPORT = re.compile(
    r"^.*?(?<![\w:])(axum|tower_http|tower|hyper|tokio|sqlx|sea_orm|diesel|"
    r"serde_json|serde|utoipa|async_trait|reqwest|tracing)(?=\s*::|\s*;|\s+as\b)"
)
REPOSITORY_IMPORT = re.compile(
    r"^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+([\w:]*repository[\w:]*)", re.IGNORECASE
)

_STRUCT = re.compile(r"\bstruct\s+(\w+)[^;{(]*([{(])")
_PUB_NAMED = re.compile(r"(?<![\w(])pub\s+(?:r#)?([A-Za-z_]\w*)\s*:(?!:)")
_PUB_TUPLE = re.compile(r"(?<![\w(])pub\s+(?!\()")


def _top_level_commas(text: str) -> int:
    depth, commas = 0, 0
    for char in text:
        depth += {"(": 1, "<": 1, "[": 1, ")": -1, ">": -1, "]": -1}.get(char, 0)
        commas += char == "," and depth == 0
    return commas


def _tuple_fields(text: str, opening: int, closing: int, name: str) -> Dict[str, int]:
    body = text[opening + 1:closing]
    return {
        f"{name}.{_top_level_commas(body[:match.start()])}": line_of(text, opening + 1 + match.start())
        for match in _PUB_TUPLE.finditer(body)
    }


def _named_fields(text: str, opening: int, closing: int) -> Dict[str, int]:
    body = text[opening + 1:closing]
    return {
        match.group(1): line_of(text, opening + 1 + match.start(1))
        for match in _PUB_NAMED.finditer(body)
    }


def public_mutable_fields(content: str) -> Dict[str, int]:
    text = code_only(content)
    fields: Dict[str, int] = {}
    for header in _STRUCT.finditer(text):
        opening = header.end() - 1
        if text[opening] == "{":
            fields.update(_named_fields(text, opening, matching(text, opening)))
        else:
            fields.update(_tuple_fields(text, opening, matching(text, opening, "()"), header.group(1)))
    return fields

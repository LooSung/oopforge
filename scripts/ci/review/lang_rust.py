"""Rust patterns for the per-file review detectors.

A test-only file (`tests.rs`, `*_test(s).rs`, inner `#![cfg(test)]`) is not
scanned. Every check reads `code_only` text: comments, strings, char literals, and
`#[cfg(test)] mod ... { }` blocks are blanked first, so a test module that
uses tokio or builds a fake is not reported.

A framework dependency is a `use` or `extern crate` of a listed crate, or any
path into one (`#[derive(serde::Serialize)]`, `::axum::Router`); a bare name
such as a local `tower` variable is not. `tracing` is listed because logging is
infrastructure; the domain crate may depend on `thiserror` and `uuid` only.

A public field is a `pub` named field (reported as `Struct.field`) or a `pub`
tuple field (`struct Money(pub i64)`, reported as `Money.0`). `pub(crate)`,
`pub(super)`, `pub(self)`, and `pub(in path)` are not public.
"""
from __future__ import annotations

import os
import re
import sys
from typing import Dict

_CI_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if _CI_DIR not in sys.path:
    sys.path.insert(0, _CI_DIR)

from archlint_rust import FN_HEAD, angle_end, code_only, is_test_file, matching, signature  # noqa: E402,F401
from .source_text import line_of  # noqa: E402

EXTENSIONS = (".rs",)

_CRATES = (r"(?:axum_extra|axum|tower_http|tower|hyper|tokio|sqlx|sea_orm|diesel|serde_json|serde|"
           r"utoipa|async_trait|reqwest|tracing_subscriber|tracing)")
_USE = r"\s*(?:pub(?:\s*\([^)]*\))?\s*)?use\b"
FRAMEWORK_IMPORT = re.compile(
    r"^(?:\s*(?:pub(?:\s*\([^)]*\))?\s*)?(?:use|extern\s+crate)\s+(?:::)?(?=" + _CRATES + r"\b)"
    r"|.*?(?<![\w:])(?:::)?(?=" + _CRATES + r"\s*::))(" + _CRATES + r")"
)
REPOSITORY_IMPORT = re.compile(
    r"^(?:" + _USE + r".*?(?<![\w:])(?=[\w:]*repository)"
    r"|.*?(?<![\w.:])(?=(?:\w+\s*::\s*)*\w*repository\w*\s*::))"
    r"((?:\w+\s*::\s*)*\w*repository\w*)", re.IGNORECASE
)

_STRUCT = re.compile(r"\bstruct\s+(\w+)\s*")
_BODY = re.compile(r"\s*(?:\(|\{|where\b[^;]*?\{)")
_PUB_NAMED = re.compile(r"(?<![\w])pub\s+(?:r#)?([A-Za-z_]\w*)\s*:(?!:)")
_PUB_TUPLE = re.compile(r"(?<![\w])pub\b(?!\s*\(\s*(?:crate|super|self)\s*\)|\s*\(\s*in\b)")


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


def _named_fields(text: str, opening: int, closing: int, name: str) -> Dict[str, int]:
    body = text[opening + 1:closing]
    return {
        f"{name}.{match.group(1)}": line_of(text, opening + 1 + match.start(1))
        for match in _PUB_NAMED.finditer(body)
    }


def _body_opening(text: str, index: int) -> int | None:
    """The `{` or `(` of a struct body after its name, skipping generics and a `where` clause."""
    if text.startswith("<", index):
        index = angle_end(text, index) + 1
    body = _BODY.match(text, index)
    return body.end() - 1 if body else None


def public_mutable_fields(content: str) -> Dict[str, int]:
    text = code_only(content)
    fields: Dict[str, int] = {}
    for header in _STRUCT.finditer(text):
        opening, name = _body_opening(text, header.end()), header.group(1)
        if opening is not None and text[opening] == "{":
            fields.update(_named_fields(text, opening, matching(text, opening), name))
        elif opening is not None:
            fields.update(_tuple_fields(text, opening, matching(text, opening, "()"), name))
    return fields

"""Rust patterns for the per-file review detectors.

A test-only file (`tests.rs`, `*_test(s).rs`, inner `#![cfg(test)]`) is not
scanned. Every check reads `code_only` text: comments, strings, char literals, and
`#[cfg(test)] mod ... { }` blocks are blanked first, so a test module that
uses tokio or builds a fake is not reported.

A framework dependency is a `use` or `extern crate` of a listed crate, or any
path into one (`#[derive(serde::Serialize)]`, `::axum::Router`); a bare name
such as a local `tower` variable is not. FRAMEWORK_IMPORT finds every one on a
line (`finditer`), so `serde::Serialize, utoipa::ToSchema` names two crates. `tracing` is listed because logging is
infrastructure; the domain crate may depend on `thiserror` and `uuid` only.

A reported field is a named field (`Struct.field`) or tuple field (`Money.0`)
whose visibility reaches beyond the domain module. Plain `pub` always does. In a
layered domain, where service and controller share the crate, so do `pub(crate)`,
`pub(in crate)`, and `super`/`self::super` paths that climb out of `domain`: the
visibility is resolved against the module path (`src/domain.rs` and
`src/domain/mod.rs` are `domain`, `src/domain/a/b.rs` is `domain::a::b`, plus
any enclosing inline `mod x { }`). Only a `src/domain.rs` or `src/domain/` right
under a `src/` is layered; a feature-nested `src/orders/domain/` is not read as
one, and in a hexagonal `domain/src/` crate every restricted `pub(..)` stays
inside the domain. A path that is not an ancestor module (`pub(in crate::service)`,
which rustc rejects) is not reported. Plain `pub` ranks above crate-wide in
the violation magnitude, so widening a field is a new finding. A struct inside
an inline mod is keyed by its path (`a::S.n`). Visibility counts only at a
field's start, after attributes, so `ty!(pub(crate))` in a type is not a field.
The path rule assumes standard module files (no `#[path]`), and macro expansion
is not seen.

In a rust-axum-slices domain crate (rust_workspace.py) only guarded structs are
read: a field lacks plain `pub` (none or `pub(..)`); or the file has an inherent
`impl Name` (`for<'a>` bounds included) with a fn returning `Result<Self | Name ..>`
(`Result<Self>`, `crate::Result<Self>` too) or `Option<Self | Name>`; or the file
has `impl TryFrom<..> for Name` or `impl FromStr for Name`. An impl builds the
struct of its name in the impl's module (its inline `mod`s plus a written
`super::`/`a::` path) or the nearest enclosing one, else the file's only struct
of that name: a factory in `mod a` guards `a::Item`, not `b::Item`. A `Result`
alias such as `DomainResult<Self>`, a free function, and a factory in another
file are not seen.
"""
from __future__ import annotations

import os
import re
import sys
from typing import Dict, List, Optional, Tuple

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
    r"(?:(?:^|;)\s*(?:pub(?:\s*\([^)]*\))?\s*)?(?:use|extern\s+crate)\s+(?:::)?(?=" + _CRATES + r"\b)"
    r"|(?<![\w:])(?:::)?(?=" + _CRATES + r"\s*::))(" + _CRATES + r")"
)
REPOSITORY_IMPORT = re.compile(
    r"^(?:" + _USE + r".*?(?<![\w:])(?=[\w:]*repository)"
    r"|.*?(?<![\w.:])(?=(?:\w+\s*::\s*)*\w*repository\w*\s*::))"
    r"((?:\w+\s*::\s*)*\w*repository\w*)", re.IGNORECASE
)

_STRUCT = re.compile(r"\bstruct\s+(\w+)\s*")
_BODY = re.compile(r"\s*(?:\(|\{|where\b[^;]*?\{)")
_VISIBILITY = r"(?<![\w])pub\b(?:\s*\(\s*(crate|self|super|in\s+[^)]*?)\s*\)|(?!\s*\(\s*in\b))"
_PUB_NAMED = re.compile(_VISIBILITY + r"\s*(?:r#)?([A-Za-z_]\w*)\s*:(?!:)")
_PUB_TUPLE = re.compile(_VISIBILITY)
_ATTRIBUTE = re.compile(r"\s*#\s*\[")
_SPACE = re.compile(r"\s*")
_DEPTH = {"(": 1, "<": 1, "[": 1, "{": 1, ")": -1, ">": -1, "]": -1, "}": -1}
_INLINE_MOD = re.compile(r"\bmod\s+(?:r#)?(\w+)\s*\{")
_LAYERED_DOMAIN = re.compile(r"(?<!/domain)/src/(?=domain(?:/|\.rs$))")
_KEYWORDS = ("crate", "self", "super", "")
_IMPL = re.compile(r"^[ \t]*impl\b\s*", re.M)
_TYPE = re.compile(r"\s*((?:\w+\s*::\s*)*)(\w+)")
_RETURNS_SELF = r"(?:::)?(?:\w+\s*::\s*)*(?:Result|Option)\s*<\s*(?:Self|{})\b(?!\s*::)"
_FOR_TYPE = re.compile(r"\bfor\b(?!\s*<)\s*((?:\w+\s*::\s*)*)(\w+)")
_FACTORY_TRAIT = re.compile(r"\s*(?:::)?(?:\w+\s*::\s*)*(?:TryFrom\s*<|FromStr\b)")
CRATE_WIDE, PUBLIC = 1, 2


def _file_module(path: str) -> Optional[List[str]]:
    """Module path of a layered domain file (`src/domain/a.rs` -> domain::a); None outside one."""
    normalized = "/" + path.replace("\\", "/").lstrip("/")
    root = _LAYERED_DOMAIN.search(normalized)
    if root is None:
        return None
    segments = normalized[root.end():].removesuffix(".rs").split("/")
    return segments[:-1] if segments[-1] == "mod" else segments


def _resolve(words: List[str], module: List[str]) -> Optional[List[str]]:
    """The ancestor module a `pub(in ..)` path names from `module`; None when it is not one."""
    scope = [] if words[0] == "crate" else list(module)
    words = words[1:] if words[0] in ("crate", "self") else words
    while words and words[0] == "super" and scope:
        scope, words = scope[:-1], words[1:]
    scope += words
    if any(word in _KEYWORDS for word in words) or module[:len(scope)] != scope:
        return None
    return scope


def _reach(restriction: Optional[str], module: Optional[List[str]]) -> Optional[int]:
    """PUBLIC for plain `pub`; CRATE_WIDE when a restriction in a layered domain resolves outside `domain`."""
    if restriction is None:
        return PUBLIC
    if module is None:
        return None
    words = re.sub(r"^in\s+|\s+|r#", "", restriction).split("::")
    scope = _resolve(words, module)
    return CRATE_WIDE if scope is not None and scope[:1] != ["domain"] else None


def _inline_modules(text: str, index: int) -> List[str]:
    """Names of the inline `mod x { }` blocks around index, outermost first."""
    return [mod.group(1) for mod in _INLINE_MOD.finditer(text, 0, index) if matching(text, mod.end() - 1) > index]


def _after_attributes(text: str, index: int) -> int:
    attribute = _ATTRIBUTE.match(text, index)
    while attribute:
        index = matching(text, attribute.end() - 1, "[]") + 1
        attribute = _ATTRIBUTE.match(text, index)
    return _SPACE.match(text, index).end()


def _field_starts(text: str, opening: int, closing: int) -> List[int]:
    """First token of each field, split at top-level commas (the `>` of `->` does not close)."""
    starts, depth = [opening + 1], 0
    for index in range(opening + 1, closing):
        char = text[index]
        if not (char == ">" and text[index - 1] == "-"):
            depth += _DEPTH.get(char, 0)
        if char == "," and depth == 0:
            starts.append(index + 1)
    return [_after_attributes(text, start) for start in starts]


def _tuple_fields(text: str, opening: int, closing: int, name: str, module) -> Dict[str, Tuple[int, int, int]]:
    fields = {}
    for position, start in enumerate(_field_starts(text, opening, closing)):
        match = _PUB_TUPLE.match(text, start, closing)
        reach = match and _reach(match.group(1), module)
        if reach:
            fields[f"{name}.{position}"] = (line_of(text, start), line_of(text, match.end() - 1), reach)
    return fields


def _named_fields(text: str, opening: int, closing: int, name: str, module) -> Dict[str, Tuple[int, int, int]]:
    fields = {}
    for start in _field_starts(text, opening, closing):
        match = _PUB_NAMED.match(text, start, closing)
        reach = match and _reach(match.group(1), module)
        if reach:
            fields[f"{name}.{match.group(2)}"] = (line_of(text, start), line_of(text, match.start(2)), reach)
    return fields


def _body_opening(text: str, index: int) -> int | None:
    """The `{` or `(` of a struct body after its name, skipping generics and a `where` clause."""
    if text.startswith("<", index):
        index = angle_end(text, index) + 1
    body = _BODY.match(text, index)
    return body.end() - 1 if body else None


def _fields(content: str, module: Optional[List[str]]) -> Dict[str, Tuple[int, int, int]]:
    text = code_only(content)
    fields: Dict[str, Tuple[int, int, int]] = {}
    for header in _STRUCT.finditer(text):
        opening, inline = _body_opening(text, header.end()), _inline_modules(text, header.start())
        name = "::".join(inline + [header.group(1)])
        scope = None if module is None else module + inline
        if opening is not None and text[opening] == "{":
            fields.update(_named_fields(text, opening, matching(text, opening), name, scope))
        elif opening is not None:
            fields.update(_tuple_fields(text, opening, matching(text, opening, "()"), name, scope))
    return fields


def public_mutable_fields(content: str) -> Dict[str, int]:
    return {name: start for name, (start, _end, _reach) in _fields(content, None).items()}


def public_mutable_fields_at(path: str, content: str) -> Dict[str, Tuple[int, int, int]]:
    """Field -> (first line, name line, reach); `reach` orders PUBLIC above CRATE_WIDE so widening is new."""
    return _fields(content, _file_module(path))


def _built_type(text: str, start: int, opening: int):
    """The type path match an impl header text[start:opening] builds: `TryFrom<..>`/`FromStr` for it, or an
    inherent impl with a fn returning Result or Option of Self or the type; None for any other impl."""
    target = _FOR_TYPE.search(text, start, opening)
    if target:
        return target if _FACTORY_TRAIT.match(text, start, opening) else None
    name = _TYPE.match(text, start)
    if not name:
        return None
    returns = re.compile(_RETURNS_SELF.format(re.escape(name.group(2))))
    signatures = (signature(text, fn) for fn in FN_HEAD.finditer(text, opening, matching(text, opening)))
    return name if any(sig and sig[3] and returns.match(sig[3]) for sig in signatures) else None


def _scope(inline: List[str], qualifiers: str) -> Tuple[str, ...]:
    """The module an impl's type path names from its inline modules: `super` climbs, `crate` restarts."""
    scope = list(inline)
    for word in re.findall(r"\w+", qualifiers):
        scope = [] if word == "crate" else scope[:-1] if word == "super" else scope + [word] * (word != "self")
    return tuple(scope)


def _factories(text: str) -> set:
    """(scope, name) of each type an impl in text builds (`_built_type`)."""
    found = set()
    for head in _IMPL.finditer(text):
        start = angle_end(text, head.end()) + 1 if text.startswith("<", head.end()) else head.end()
        opening = text.find("{", start)
        built = None if opening < 0 or ";" in text[start:opening] else _built_type(text, start, opening)
        if built:
            found.add((_scope(_inline_modules(text, head.start()), built.group(1)), built.group(2)))
    return found


def _built_structs(factories: set, structs: List[Tuple[str, ...]]) -> set:
    """Structs the factories build: the one of the name in the factory's scope or the nearest enclosing
    scope (`mod a { impl Item }` is not `b::Item`); with none enclosing, the file's only one of the name."""
    built = set()
    for scope, name in factories:
        named = [struct for struct in structs if struct[-1] == name]
        enclosing = [struct for struct in named if struct[:-1] == scope[:len(struct) - 1]]
        chosen = max(enclosing, key=len, default=None) or (named[0] if len(named) == 1 else None)
        built |= {chosen} if chosen else set()
    return built


def _guarded(text: str) -> set:
    headers = [(header, tuple(_inline_modules(text, header.start()) + [header.group(1)])) for header in _STRUCT.finditer(text)]
    built, guarded = _built_structs(_factories(text), [key for _, key in headers]), set()
    for header, key in headers:
        opening = _body_opening(text, header.end())
        closing = None if opening is None else matching(text, opening, "{}" if text[opening] == "{" else "()")
        hidden = closing is not None and any(
            start < closing and not ((plain := _PUB_TUPLE.match(text, start)) and plain.group(1) is None)
            for start in _field_starts(text, opening, closing))
        if hidden or key in built:
            guarded.add("::".join(key))
    return guarded


def guarded_public_fields(content: str) -> Dict[str, Tuple[int, int, int]]:
    """Plain-`pub` fields of guarded structs, read as a whole-crate domain (no layered reach)."""
    guarded = _guarded(code_only(content))
    return {name: field for name, field in _fields(content, None).items() if name.rsplit(".", 1)[0] in guarded}

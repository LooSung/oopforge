"""Adapter: scan a set of files into candidate Violations.

Per-file detectors:
  - FILE_TOO_LONG                 code file > 300 lines
  - SKILL_FILE_TOO_LONG           skills/**/*.md > 200 lines
  - DOMAIN_FRAMEWORK_IMPORT       a file under a `domain/` folder imports a framework
                                  (each one a Rust line names, braced `use {..}` too)
  - METHOD_TOO_LONG               Python/Java/Kotlin/TypeScript/Rust method > 20 lines;
                                  a Rust match table is skipped (method_length.py)
  - PUBLIC_MUTABLE_DOMAIN_FIELD   public field on a mutable domain dataclass
  - ARCHLINT_CONTROLLER_REPOSITORY presentation imports a repository directly

A `.rs` file in a rust-axum-slices workspace (rust_workspace.py, from the
Cargo.toml texts passed as `manifests`) is a domain file only under a listed
domain crate; there the import check drops `domain_allow` crates and the field
check reads guarded structs only (lang_rust.guarded_public_fields).

Per-language patterns live in lang_<language>.py; project-root archlint reuse
lives in archlint_adapter.py.
"""
from __future__ import annotations

from types import ModuleType
from typing import Dict, List, Optional, Tuple

from . import lang_java, lang_kotlin, lang_python, lang_rust, lang_typescript
from .method_length import scan_methods
from .rust_workspace import SlicesWorkspaces
from .model import (
    ARCHLINT_CONTROLLER_REPOSITORY,
    CodeLocation,
    DOMAIN_FRAMEWORK_IMPORT,
    FILE_TOO_LONG,
    LineRange,
    METHOD_TOO_LONG,
    PUBLIC_MUTABLE_DOMAIN_FIELD,
    RuleCatalog,
    SKILL_FILE_TOO_LONG,
    Violation,
)

FILE_LIMIT = 300
SKILL_LIMIT = 200
METHOD_LIMIT = 20

_LANGUAGES = (lang_java, lang_kotlin, lang_python, lang_typescript, lang_rust)


def _language(path: str) -> Optional[ModuleType]:
    for language in _LANGUAGES:
        if path.endswith(language.EXTENSIONS):
            return language
    return None


def _norm(path: str) -> str:
    return "/" + path.replace("\\", "/").lstrip("/")


def _is_code_file(path: str) -> bool:
    return _language(path) is not None


def _is_skill_file(path: str) -> bool:
    return "/skills/" in _norm(path) and path.endswith(".md")


def _is_domain_file(path: str, workspaces: SlicesWorkspaces) -> bool:
    if workspaces.contains(path):
        return workspaces.is_domain(path)
    rust_module_root = _norm(path).endswith("/domain.rs")
    return ("/domain/" in _norm(path) or rust_module_root) and _is_code_file(path)


def _is_presentation_file(path: str) -> bool:
    return "/presentation/" in _norm(path) and _is_code_file(path)


def _code(path: str, content: str) -> str:
    """Languages with a `code_only` lexer hide comments, strings, and test modules."""
    lexer = getattr(_language(path), "code_only", None)
    return lexer(content) if lexer else content


def _is_test_source(path: str, content: str) -> bool:
    is_test = getattr(_language(path), "is_test_file", None)
    return bool(is_test and is_test(path, content))


def _line_count(content: str) -> int:
    if content == "":
        return 0
    return len(content.splitlines())


def _detect_file_too_long(path: str, content: str) -> List[Violation]:
    total = _line_count(content)
    if total <= FILE_LIMIT:
        return []
    return [Violation(
        FILE_TOO_LONG,
        CodeLocation(path, LineRange(1, total)),
        subject_key=path,
        message=f"file is {total} lines (limit {FILE_LIMIT}); a reviewer should hold "
                f"a diff in one sitting.",
    )]


def _detect_skill_too_long(path: str, content: str) -> List[Violation]:
    total = _line_count(content)
    if total <= SKILL_LIMIT:
        return []
    return [Violation(
        SKILL_FILE_TOO_LONG,
        CodeLocation(path, LineRange(1, total)),
        subject_key=path,
        message=f"skill file is {total} lines (limit {SKILL_LIMIT}); one concept "
                f"per skill -- split it.",
    )]


def _framework_imports(path: str, content: str) -> List[Tuple[int, str]]:
    """(line, framework) per import; Rust reads the whole file (braced `use {..}` groups too, lang_rust)."""
    language, code = _language(path), _code(path, content)
    whole_file = getattr(language, "framework_imports", None)
    if whole_file:
        return whole_file(code)
    return [(idx, match.group(1)) for idx, line in enumerate(code.splitlines(), start=1)
            for match in language.FRAMEWORK_IMPORT.finditer(line)]


def _detect_domain_framework_import(path: str, content: str, allowed=frozenset()) -> List[Violation]:
    """Each framework once per line, minus allowed; only Rust finds more than one on a line."""
    found = dict.fromkeys(hit for hit in _framework_imports(path, content) if hit[1] not in allowed)
    return [Violation(
        DOMAIN_FRAMEWORK_IMPORT,
        CodeLocation(path, LineRange(idx, idx)),
        subject_key=f"{path}::import:{symbol}",
        message=f"domain file imports framework '{symbol}'; the domain layer "
                f"must not depend on frameworks.",
    ) for idx, symbol in sorted(found, key=lambda hit: hit[0])]


def _detect_method_too_long(path: str, content: str) -> List[Violation]:
    out: List[Violation] = []
    for method in scan_methods(path, content):
        if method.length <= METHOD_LIMIT or method.match_table:
            continue
        out.append(Violation(
            METHOD_TOO_LONG,
            CodeLocation(path, LineRange(method.start, method.end)),
            subject_key=f"{path}::{method.name}",
            message=f"method '{method.name}' is {method.length} lines "
                    f"(limit {METHOD_LIMIT}); extract one responsibility.",
            magnitude=method.length,
        ))
    return out


def _public_fields(path: str, content: str) -> Dict[str, Tuple[int, int, Optional[int]]]:
    """Field -> (first line, last line, reach); only Rust ranks reach, so widening a field is new."""
    language = _language(path)
    by_path = getattr(language, "public_mutable_fields_at", None)
    if by_path:
        return by_path(path, content)
    return {name: (line, line, None) for name, line in language.public_mutable_fields(content).items()}


def _detect_public_mutable_domain(path: str, content: str, guarded_only: bool = False) -> List[Violation]:
    fields = lang_rust.guarded_public_fields(content) if guarded_only else _public_fields(path, content)
    return [
        Violation(
            PUBLIC_MUTABLE_DOMAIN_FIELD,
            CodeLocation(path, LineRange(start, end)),
            subject_key=f"{path}::field:{name}",
            message=f"domain dataclass field '{name}' is publicly mutable; "
                    f"callers can bypass the invariant.",
            magnitude=reach,
        )
        for name, (start, end, reach) in fields.items()
    ]


def _detect_presentation_repository(path: str, content: str) -> List[Violation]:
    pattern = _language(path).REPOSITORY_IMPORT
    out: List[Violation] = []
    for line, raw in enumerate(_code(path, content).splitlines(), start=1):
        match = pattern.match(raw)
        if match:
            out.append(Violation(
                ARCHLINT_CONTROLLER_REPOSITORY,
                CodeLocation(path, LineRange(line, line)),
                subject_key=f"{path}::repository-import:{match.group(1).lower()}",
                message="presentation code imports a repository directly; "
                        "route through an application service.",
            ))
    return out


def _scan_file(path: str, content: str, catalog: RuleCatalog, workspaces: SlicesWorkspaces) -> List[Violation]:
    out: List[Violation] = []
    domain, slices = _is_domain_file(path, workspaces), workspaces.contains(path)
    if catalog.is_enabled(FILE_TOO_LONG) and _is_code_file(path):
        out.extend(_detect_file_too_long(path, content))
    if catalog.is_enabled(SKILL_FILE_TOO_LONG) and _is_skill_file(path):
        out.extend(_detect_skill_too_long(path, content))
    if catalog.is_enabled(DOMAIN_FRAMEWORK_IMPORT) and domain:
        out.extend(_detect_domain_framework_import(path, content, workspaces.domain_allow(path)))
    if catalog.is_enabled(METHOD_TOO_LONG) and _is_code_file(path):
        out.extend(_detect_method_too_long(path, content))
    if catalog.is_enabled(PUBLIC_MUTABLE_DOMAIN_FIELD) and domain:
        out.extend(_detect_public_mutable_domain(path, content, slices))
    if (catalog.is_enabled(ARCHLINT_CONTROLLER_REPOSITORY)
            and _is_presentation_file(path)):
        out.extend(_detect_presentation_repository(path, content))
    return out


def scan(files: Dict[str, str], catalog: RuleCatalog,
         manifests: Optional[Dict[str, str]] = None) -> List[Violation]:
    """files maps path -> content at one ref; manifests maps Cargo.toml paths at that ref to their text."""
    workspaces = SlicesWorkspaces(manifests or {})
    out: List[Violation] = []
    for path, content in files.items():
        if not (catalog.excludes(path) or _is_test_source(path, content)):
            out.extend(_scan_file(path, content, catalog, workspaces))
    return out

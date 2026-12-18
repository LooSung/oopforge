"""Shared stdlib-only Python, Java, Kotlin, TypeScript, and Rust method span scanner.

A Rust span is marked `match_table`, which METHOD_TOO_LONG does not report, when
its body is a match table. Read on the `code_only` text (comments, strings, and
`#[cfg(test)]` modules blanked; their lines still count):
  1. the body is one `match` expression, before it at most one statement that
     ends in `;` on its own single line (such as `let` or `use Kind::*;`), and
     after it nothing but an optional `;`;
  2. `match`, its scrutinee, and the `{` that opens the arms are on one line;
  3. the arms split at top-level commas and at the `}` closing an arm whose body
     is a `{ }` block; every arm has a top-level `=>` and spans at most two
     lines, from its first token to its comma or closing `}`.
Anything else is measured as before: a second statement, code after the match,
a wrapper such as `Ok(match ..)`, a multi-line scrutinee, an arm of three or
more lines (comment lines inside it count), or a piece without `=>`, such as a
closure's `|a, b|` split at its comma. Other languages have no exception.
"""
from __future__ import annotations

import ast
import re
from dataclasses import dataclass

from .lang_rust import FN_HEAD as _RUST_FN, code_only as _rust_code, signature as _rust_signature


@dataclass(frozen=True)
class MethodSpan:
    name: str
    start: int
    end: int
    match_table: bool = False

    @property
    def length(self) -> int:
        return self.end - self.start + 1


class _PythonMethods(ast.NodeVisitor):
    def __init__(self) -> None:
        self.scope: list[str] = []
        self.methods: list[MethodSpan] = []

    def visit_ClassDef(self, node: ast.ClassDef) -> None:
        self.scope.append(node.name)
        self.generic_visit(node)
        self.scope.pop()

    def visit_FunctionDef(self, node: ast.FunctionDef) -> None:
        self._visit_function(node)

    def visit_AsyncFunctionDef(self, node: ast.AsyncFunctionDef) -> None:
        self._visit_function(node)

    def _visit_function(
        self, node: ast.FunctionDef | ast.AsyncFunctionDef
    ) -> None:
        if node.end_lineno is not None:
            name = ".".join([*self.scope, node.name])
            self.methods.append(MethodSpan(name, node.lineno, node.end_lineno))
        self.scope.append(node.name)
        self.generic_visit(node)
        self.scope.pop()


_JAVA_METHOD = re.compile(
    r"(?m)^[ \t]*(?:@[\w.]+(?:\([^)]*\))?\s+)*"
    r"(?:(?:public|protected|private|static|final|abstract|synchronized|native|"
    r"strictfp|default)\s+)*(?:<[^>{}]+>\s+)?"
    r"(?:[\w.$<>\[\],?]+\s+)?(?P<name>[A-Za-z_$][\w$]*)\s*"
    r"\((?P<params>[^;{}]*)\)\s*(?:throws\s+[^{]+)?\{"
)
_JAVA_CONTROL = {"if", "for", "while", "switch", "catch", "try", "do"}
_KOTLIN_FUN = re.compile(
    r"(?m)^(?P<indent>[ \t]*)(?:@[\w.:]+(?:\([^)]*\))?\s+)*"
    r"(?:(?:public|protected|private|internal|override|open|final|abstract|"
    r"suspend|inline|operator|infix|tailrec|external)\s+)*"
    r"fun\s+(?:<[^>]+>\s*)?(?:[\w.<>?]+\.)?(?P<name>[A-Za-z_]\w*)\s*\("
)
_KOTLIN_BODY = re.compile(r"[ \t]*(?::[ \t]*[^={\n]+?)?[ \t]*([={])")
_TS_FUNCTION = re.compile(
    r"(?m)^[ \t]*(?:export\s+)?(?:default\s+)?"
    r"(?:(?:public|private|protected|static|async|override|abstract)\s+)*"
    r"(?:function\s*\*?\s*|(?:const|let)\s+)?(?P<name>[A-Za-z_$][\w$]*)\s*"
    r"(?:<[^>(){}]*>)?\s*(?::[^=\n]+)?(?:=\s*(?:async\s+)?)?\("
)
_TS_BODY = re.compile(r"[ \t]*(?::[ \t]*[^{;=\n]+?)?[ \t]*(?:=>)?[ \t]*\{")
_TS_CONTROL = {"if", "for", "while", "switch", "catch", "return", "await", "typeof", "new"}
_TABLE_HEAD = re.compile(r"\s*(?:[^;\n]*;[ \t]*\n)?\s*match\b[^{\n]*\{")
_ARM_DEPTH = {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}
_JAVA_NOISE = re.compile(
    r"//[^\n]*|/\*.*?\*/|\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\])*'",
    re.DOTALL,
)


def _python_methods(content: str) -> list[MethodSpan]:
    try:
        tree = ast.parse(content)
    except SyntaxError:
        return []
    visitor = _PythonMethods()
    visitor.visit(tree)
    return visitor.methods


def _strip_java_noise(content: str) -> str:
    return _JAVA_NOISE.sub(
        lambda match: re.sub(r"[^\n]", " ", match.group()),
        content,
    )


def _matching_brace(content: str, opening: int) -> int | None:
    depth = 0
    for index in range(opening, len(content)):
        if content[index] == "{":
            depth += 1
        elif content[index] == "}":
            depth -= 1
            if depth == 0:
                return index
    return None


def _java_methods(content: str) -> list[MethodSpan]:
    clean = _strip_java_noise(content)
    methods: list[MethodSpan] = []
    for match in _JAVA_METHOD.finditer(clean):
        name = match.group("name")
        if name in _JAVA_CONTROL:
            continue
        opening = clean.find("{", match.start(), match.end())
        closing = _matching_brace(clean, opening)
        if closing is None:
            continue
        start = clean.count("\n", 0, match.start()) + 1
        end = clean.count("\n", 0, closing) + 1
        arity = 0 if not match.group("params").strip() else match.group("params").count(",") + 1
        methods.append(MethodSpan(f"{name}/{arity}", start, end))
    return methods


def _matching_paren(content: str, opening: int) -> int | None:
    depth = 0
    for index in range(opening, len(content)):
        depth += {"(": 1, ")": -1}.get(content[index], 0)
        if depth == 0:
            return index
    return None


def _expression_end(lines: list[str], first: int, indent: int) -> int:
    """An expression body ends before the next line at the same or lower indent.

    A closing bracket at the function's own indent still belongs to it.
    """
    end = first
    for number in range(first + 1, len(lines) + 1):
        line = lines[number - 1]
        depth = len(line) - len(line.lstrip())
        if not line.strip() or depth > indent:
            end = number if line.strip() else end
            continue
        if depth == indent and line.lstrip()[0] in ")]}":
            end = number
            continue
        break
    return end


def _kotlin_span_end(clean: str, lines: list[str], body: re.Match, indent: int) -> int | None:
    if body.group(1) == "{":
        closing = _matching_brace(clean, body.end() - 1)
        return None if closing is None else clean.count("\n", 0, closing) + 1
    return _expression_end(lines, clean.count("\n", 0, body.end()) + 1, indent)


def _kotlin_methods(content: str) -> list[MethodSpan]:
    clean = _strip_java_noise(content)
    lines = clean.splitlines()
    methods: list[MethodSpan] = []
    for match in _KOTLIN_FUN.finditer(clean):
        closing = _matching_paren(clean, match.end() - 1)
        body = None if closing is None else _KOTLIN_BODY.match(clean, closing + 1)
        if body is None:
            continue
        end = _kotlin_span_end(clean, lines, body, len(match.group("indent")))
        if end is None:
            continue
        params = clean[match.end():closing]
        arity = len([part for part in params.split(",") if part.strip()])
        start = clean.count("\n", 0, match.start()) + 1
        methods.append(MethodSpan(f"{match.group('name')}/{arity}", start, end))
    return methods


def _typescript_methods(content: str) -> list[MethodSpan]:
    """Block bodies only; an arrow function with an expression body is not measured."""
    clean = _strip_java_noise(re.sub(r"`(?:\\.|[^`\\])*`", lambda m: re.sub(r"[^\n]", " ", m.group()), content))
    methods: list[MethodSpan] = []
    for match in _TS_FUNCTION.finditer(clean):
        if match.group("name") in _TS_CONTROL:
            continue
        closing = _matching_paren(clean, match.end() - 1)
        body = None if closing is None else _TS_BODY.match(clean, closing + 1)
        brace = None if body is None else _matching_brace(clean, body.end() - 1)
        if brace is None:
            continue
        params = clean[match.end():closing]
        arity = len([part for part in params.split(",") if part.strip()])
        start = clean.count("\n", 0, match.start()) + 1
        end = clean.count("\n", 0, brace) + 1
        methods.append(MethodSpan(f"{match.group('name')}/{arity}", start, end))
    return methods


def _arms(clean: str, opening: int, closing: int) -> list[tuple[int, int, bool]]:
    """(first, last, has `=>`) of each arm between a match's braces."""
    arms, start, depth, arrow, block = [], None, 0, False, False
    for index in range(opening + 1, closing):
        char = clean[index]
        if start is None and (char.isspace() or char == ","):
            continue
        if start is None:
            start, arrow, block = index, False, False
        if depth == 0 and clean.startswith("=>", index):
            arrow, block = True, clean[index + 2:closing].lstrip().startswith("{")
        depth += _ARM_DEPTH.get(char, 0)
        if depth == 0 and (char == "," or (char == "}" and block)):
            arms.append((start, index, arrow))
            start = None
    if start is not None:
        arms.append((start, len(clean[:closing].rstrip()) - 1, arrow))
    return arms


def _is_match_table(clean: str, opening: int, closing: int) -> bool:
    """The fn body between these braces is a match table (module docstring)."""
    head = _TABLE_HEAD.match(clean, opening + 1, closing)
    table_end = None if head is None else _matching_brace(clean, head.end() - 1)
    if table_end is None or table_end >= closing or clean[table_end + 1:closing].strip() not in ("", ";"):
        return False
    arms = _arms(clean, head.end() - 1, table_end)
    return bool(arms) and all(arrow and clean.count("\n", first, last) < 2 for first, last, arrow in arms)


def _rust_methods(content: str) -> list[MethodSpan]:
    """Fns with a body; a trait fn that ends in `;` is not measured."""
    clean = _rust_code(content)
    methods: list[MethodSpan] = []
    for match in _RUST_FN.finditer(clean):
        sig = _rust_signature(clean, match)
        body = None if sig is None or clean[sig[2]] != "{" else sig[2]
        brace = None if body is None else _matching_brace(clean, body)
        if brace is None:
            continue
        params = clean[sig[0] + 1:sig[1]]
        arity = len([part for part in params.split(",") if part.strip()])
        start = clean.count("\n", 0, match.start()) + 1
        end = clean.count("\n", 0, brace) + 1
        methods.append(MethodSpan(f"{match.group('name')}/{arity}", start, end, _is_match_table(clean, body, brace)))
    return methods


def scan_methods(path: str, content: str) -> list[MethodSpan]:
    if path.endswith(".py"):
        return _python_methods(content)
    if path.endswith(".java"):
        return _java_methods(content)
    if path.endswith(".kt"):
        return _kotlin_methods(content)
    if path.endswith(".ts"):
        return _typescript_methods(content)
    if path.endswith(".rs"):
        return _rust_methods(content)
    return []

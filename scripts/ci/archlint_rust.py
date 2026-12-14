"""Rust rules for archlint.py, also reused by the domain review.

Layered: a layer is a directory module (`controller/`, `service/`,
`repository/`, `domain/`); `src/controller.rs` beside `src/controller/` is that
folder's module root. A controller file must not name the repository module
by path (`crate::repository`, `super::repository`, `my_app::repository`, or
`repository::` inside a grouped `use`).

CQRS: `*command_service.rs` and `*query_service.rs`. A query service has no
mutating call and no `&mut self` receiver. In a command service, an inherent
`pub fn` / `pub async fn` and every fn of an `impl Trait for Type` block do not
return a read-shaped type. A fn without `->` returns `()`, which is allowed.

Test code is skipped: `target/` and `tests/` directories, `tests.rs`,
`*_test.rs`, `*_tests.rs`, files with an inner `#![cfg(test)]`, and
`#[cfg(test)] mod name { ... }` blocks inside a file.
Pure stdlib.
"""
import os
import re

LAYERS = {"controller", "service", "repository", "domain"}
LAYER_FILE = re.compile(r"(controller|service|repository)", re.I)
SKIP_DIRS = {"target", "tests"}
TEST_FILE = re.compile(r"^(tests|.*_tests?)\.rs$")
NOISE = re.compile(
    r"//[^\n]*|/\*.*?\*/"
    r"|(?<![\w])b?r(#*)\".*?\"\1"
    r"|\"(?:\\.|[^\"\\])*\""
    r"|(?<![\w])b?'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]{1,6}\}|.)|[^\\'\n])'",
    re.DOTALL,
)
TEST_CRATE = re.compile(r"^\s*#!\[cfg\(test\)\]", re.M)
TEST_MODULE = re.compile(r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*\{")
REPOSITORY_PATH = re.compile(r"(?<![\w])repository::|::\s*repository\b")
MUT_SELF = re.compile(r"&\s*(?:'\w+\s+)?mut\s+self\b")
PUB_FN = re.compile(r"^[ \t]*pub[ \t]+(?:(?:const|async|unsafe)[ \t]+)*fn[ \t]+(\w+)[^(]*\(", re.M)
IMPL_FN = re.compile(r"^[ \t]*(?:(?:const|async|unsafe)[ \t]+)*fn[ \t]+(\w+)[^(]*\(", re.M)
TRAIT_IMPL = re.compile(r"^[ \t]*(?:unsafe[ \t]+)?impl\b[^{;]*\bfor\b[^{;]*\{", re.M)
SIGNATURE_TAIL = re.compile(r"\s*(?:->\s*([^{;]+?))?\s*(?:where\b[^{;]*)?[{;]")


def _blank(match):
    return re.sub(r"[^\n]", " ", match.group())


def matching(text, opening, pair="{}"):
    depth = 0
    for index in range(opening, len(text)):
        depth += {pair[0]: 1, pair[1]: -1}.get(text[index], 0)
        if depth == 0:
            return index
    return len(text) - 1


def code_only(text):
    """Comments, strings, chars, and `#[cfg(test)]` modules become spaces; newlines stay."""
    clean = NOISE.sub(_blank, text)
    match = TEST_MODULE.search(clean)
    while match:
        end = matching(clean, match.end() - 1) + 1
        clean = clean[:match.start()] + re.sub(r"[^\n]", " ", clean[match.start():end]) + clean[end:]
        match = TEST_MODULE.search(clean, end)
    return clean


def _read(path):
    with open(path, encoding="utf-8") as fh:
        return fh.read()


def is_test_file(path, text):
    return bool(TEST_FILE.match(os.path.basename(path)) or TEST_CRATE.search(text))


def rust_files(root):
    for d, dirs, fs in os.walk(root):
        dirs[:] = [x for x in dirs if x not in SKIP_DIRS]
        for f in fs:
            path = os.path.join(d, f)
            if f.endswith(".rs") and not is_test_file(path, _read(path)):
                yield path


def _home(path):
    """The folder a file belongs to; `controller.rs` beside `controller/` belongs to that folder."""
    stem = path[:-len(".rs")]
    if os.path.basename(stem) in LAYERS and os.path.isdir(stem):
        return stem
    return os.path.dirname(path)


def layer_tag(path):
    home = os.path.basename(_home(path))
    if home in LAYERS:
        return home
    match = LAYER_FILE.search(os.path.basename(path))
    return match.group(1).lower() if match else None


def check_layered(root):
    v, by_dir = [], {}
    for path in rust_files(root):
        tag = layer_tag(path)
        if tag:
            by_dir.setdefault(_home(path), set()).add(tag)
    for d, tags in by_dir.items():
        if len(tags) >= 2:
            v.append(f"L1 flat-package: {os.path.relpath(d, root)} mixes layers {sorted(tags)} in one folder")
    for path in rust_files(root):
        tag, rel = layer_tag(path), os.path.relpath(path, root)
        if tag and os.path.basename(_home(path)) != tag:
            v.append(f"L1 misplaced: {rel} should be under {tag}/")
        if tag == "controller" and REPOSITORY_PATH.search(code_only(_read(path))):
            v.append(f"L2 controller->repository: {rel} references the repository module directly")
    return v


def _public_fns(code):
    yield from PUB_FN.finditer(code)
    for block in TRAIT_IMPL.finditer(code):
        yield from IMPL_FN.finditer(code, block.end(), matching(code, block.end() - 1))


def _command_violations(rel, code, read_shaped):
    v = []
    for match in _public_fns(code):
        tail = SIGNATURE_TAIL.match(code, matching(code, match.end() - 1, "()") + 1)
        ret = tail.group(1) if tail else None
        if ret and read_shaped.search(ret):
            v.append(f"C2 command-returns-read: {rel}::{match.group(1)} returns read-shaped '{' '.join(ret.split())}'")
    return v


def check_cqrs(root, mutating, read_shaped):
    v = []
    for path in rust_files(root):
        name, rel = os.path.basename(path), os.path.relpath(path, root)
        code = code_only(_read(path))
        if name.endswith("query_service.rs") and (mutating.search(code) or MUT_SELF.search(code)):
            v.append(f"C1 query-mutation: {rel} contains a mutating operation")
        if name.endswith("command_service.rs"):
            v += _command_violations(rel, code, read_shaped)
    return v

"""Rust rules for archlint.py, also reused by the domain review.

Layered: a layer is a directory module (`controller/`, `service/`,
`repository/`, `domain/`); `src/controller.rs` beside `src/controller/` is that
folder's module root. A controller file must not name the repository module
by path (`crate::repository`, `super::repository`, `my_app::repository`,
`repository::` anywhere, or a `repository` segment in a `use`, such as
`use crate::{repository as repo}`).

CQRS: `*command_service.rs` and `*query_service.rs`. A query service has no
mutating call and no `&mut self` receiver. In a command service, an inherent
`pub` fn (any `pub(...)` too) and every fn directly in an `impl Trait for Type`
block do not return a read-shaped type. A fn without `->` returns `()`, which
is allowed.

Test code is skipped: `target/` and `tests/` directories, `tests.rs`,
`*_test.rs`, `*_tests.rs`, files with an inner `#![cfg(test)]`, and
`#[cfg(test)] mod name { ... }` blocks inside a file. `rust_files` and
`check_layered` also leave out the folders in `skip`: `archlint.py layered`
passes the rust-axum-slices workspaces there (archlint_slices.py), which
also reads `use` trees with `use_paths`, the inline `mod x { }` blocks around an
item with `inline_modules`, and a `type` to its `;` with `top_level_end`.
Pure stdlib.
"""
import os
import re

LAYERS = {"controller", "service", "repository", "domain"}
LAYER_FILE = re.compile(r"(controller|service|repository)", re.I)
SKIP_DIRS = {"target", "tests"}
TEST_FILE = re.compile(r"^(tests|.*_tests?)\.rs$")
NOISE = re.compile(
    r"//[^\n]*|/\*"
    r"|(?<![\w])b?r(#*)\".*?\"\1"
    r"|\"(?:\\.|[^\"\\])*\""
    r"|(?<![\w])b?'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]{1,6}\}|.)|[^\\'\n])'",
    re.DOTALL,
)
TEST_CRATE = re.compile(r"^\s*#!\[cfg\(test\)\]", re.M)
TEST_MODULE = re.compile(r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*\{")
REPOSITORY_PATH = re.compile(r"(?<![\w.])repository\s*::|::\s*repository\b")
USE_STATEMENT = re.compile(r"\buse\s[^;]*;")
USE_TOKEN = re.compile(r"::|[{},*]|(?:r#)?\w+")
REPOSITORY_SEGMENT = re.compile(r"(?<![\w])repository\b")
MUT_SELF = re.compile(r"&\s*(?:'\w+\s+)?mut\s+self\b")
FN_HEAD = re.compile(
    r"^[ \t]*(?P<vis>pub\b(?:\s*\([^)]*\))?\s*)?(?:(?:const|async|unsafe|extern)\s+)*fn\s+(?P<name>\w+)\s*", re.M)
TRAIT_IMPL = re.compile(r"^[ \t]*(?:unsafe[ \t]+)?impl\b[^{;]*\bfor\b(?!\s*<)[^{;]*\{", re.M)
RETURN_TYPE = re.compile(r"\s*->\s*(.*?)\s*(?:\bwhere\b.*)?$", re.S)
DEPTH = {"(": 1, "[": 1, ")": -1, "]": -1}
INLINE_MOD = re.compile(r"\bmod\s+(?:r#)?(\w+)\s*\{")


def _blank(match):
    return re.sub(r"[^\n]", " ", match.group())


def matching(text, opening, pair="{}"):
    depth = 0
    for index in range(opening, len(text)):
        depth += {pair[0]: 1, pair[1]: -1}.get(text[index], 0)
        if depth == 0:
            return index
    return len(text) - 1


def _block_comment_end(text, index):
    depth = 1
    while depth and index < len(text):
        step = text[index:index + 2]
        depth += {"/*": 1, "*/": -1}.get(step, 0)
        index += 2 if step in ("/*", "*/") else 1
    return index


def _strip_noise(text):
    parts, pos = [], 0
    for match in iter(lambda: NOISE.search(text, pos), None):
        end = _block_comment_end(text, match.end()) if match.group() == "/*" else match.end()
        parts += [text[pos:match.start()], re.sub(r"[^\n]", " ", text[match.start():end])]
        pos = end
    return "".join(parts) + text[pos:]


def code_only(text):
    """Comments (nested too), strings, chars, and `#[cfg(test)]` modules become spaces; newlines stay."""
    clean = _strip_noise(text)
    match = TEST_MODULE.search(clean)
    while match:
        end = matching(clean, match.end() - 1) + 1
        clean = clean[:match.start()] + re.sub(r"[^\n]", " ", clean[match.start():end]) + clean[end:]
        match = TEST_MODULE.search(clean, end)
    return clean


def angle_end(text, opening):
    """Index of the `>` closing `<` at opening; the `>` of `->` does not count."""
    depth = 0
    for index in range(opening, len(text)):
        if text[index] == "<":
            depth += 1
        elif text[index] == ">" and text[index - 1] != "-":
            depth -= 1
            if depth == 0:
                return index
    return len(text) - 1


def top_level_end(text, index):
    """Index of the first `{` or `;` outside brackets and parentheses, e.g. after `-> [u8; 4]`."""
    depth = 0
    for index in range(index, len(text)):
        if depth == 0 and text[index] in "{;":
            return index
        depth += DEPTH.get(text[index], 0)
    return len(text) - 1


def signature(code, head):
    """(open_paren, close_paren, end, return_type) of a FN_HEAD match; `code[end]` is `{` or `;`."""
    index = head.end()
    if code.startswith("<", index):
        index = angle_end(code, index) + 1
    index += len(code[index:]) - len(code[index:].lstrip())
    if not code.startswith("(", index):
        return None
    close = matching(code, index, "()")
    end = top_level_end(code, close + 1)
    ret = RETURN_TYPE.match(code[close + 1:end])
    return index, close, end, ret.group(1) if ret else None


def inline_modules(text, index):
    """Names of the inline `mod x { }` blocks around index, outermost first."""
    return [mod.group(1) for mod in INLINE_MOD.finditer(text, 0, index) if matching(text, mod.end() - 1) > index]


def references_repository(code):
    uses = (match.group() for match in USE_STATEMENT.finditer(code))
    return bool(REPOSITORY_PATH.search(code) or any(REPOSITORY_SEGMENT.search(use) for use in uses))


def use_paths(tree):
    """Each full path of a `use` tree (the text after `use`) as a segment list: braces expanded, `as`
    aliases and a non-leading `self` dropped, a leading `::` kept as an empty first segment."""
    tokens = [token[2:] if token.startswith("r#") else token for token in USE_TOKEN.findall(tree)]
    return _use_tree(tokens, 0, [])[0]


def _use_tree(tokens, index, prefix):
    """(paths, next index) of the tree at index, below prefix; stops at `,` or `}`."""
    path = list(prefix)
    while index < len(tokens) and tokens[index] not in (",", "}"):
        token = tokens[index]
        if token == "{":
            return _use_group(tokens, index + 1, path)
        if token == "::" and not path:
            path.append("")
        elif token not in ("::", "as") and not (token == "self" and path):
            path.append(token)
        index += 2 if token == "as" else 1
    return ([path] if path else []), index


def _use_group(tokens, index, prefix):
    """(paths, index after the closing `}`) of a braced list below prefix."""
    paths = []
    while index < len(tokens) and tokens[index] != "}":
        if tokens[index] == ",":
            index += 1
            continue
        found, index = _use_tree(tokens, index, prefix)
        paths += found
    return paths, index + 1


def _read(path):
    with open(path, encoding="utf-8") as fh:
        return fh.read()


def is_test_file(path, text):
    return bool(TEST_FILE.match(os.path.basename(path)) or TEST_CRATE.search(text))


def rust_files(root, skip=()):
    skip = {os.path.normpath(folder) for folder in skip}
    for d, dirs, fs in os.walk(root):
        if os.path.normpath(d) in skip:
            dirs[:] = []
            continue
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


def check_layered(root, skip=()):
    v, by_dir = [], {}
    for path in rust_files(root, skip):
        tag = layer_tag(path)
        if tag:
            by_dir.setdefault(_home(path), set()).add(tag)
    for d, tags in by_dir.items():
        if len(tags) >= 2:
            v.append(f"L1 flat-package: {os.path.relpath(d, root)} mixes layers {sorted(tags)} in one folder")
    for path in rust_files(root, skip):
        tag, rel = layer_tag(path), os.path.relpath(path, root)
        if tag and os.path.basename(_home(path)) != tag:
            v.append(f"L1 misplaced: {rel} should be under {tag}/")
        if tag == "controller" and references_repository(code_only(_read(path))):
            v.append(f"L2 controller->repository: {rel} references the repository module directly")
    return v


def _brace_depth(code, start, end):
    return code.count("{", start, end) - code.count("}", start, end)


def _public_fns(code):
    """Any `pub` fn, plus fns directly in an `impl Trait for Type` block (not fns nested in their bodies)."""
    yield from (head for head in FN_HEAD.finditer(code) if head.group("vis"))
    for block in TRAIT_IMPL.finditer(code):
        for head in FN_HEAD.finditer(code, block.end(), matching(code, block.end() - 1)):
            if not head.group("vis") and _brace_depth(code, block.end(), head.start()) == 0:
                yield head


def _command_violations(rel, code, read_shaped):
    v = []
    for head in _public_fns(code):
        sig = signature(code, head)
        ret = sig[3] if sig else None
        if ret and read_shaped.search(ret):
            v.append(f"C2 command-returns-read: {rel}::{head.group('name')} returns read-shaped '{' '.join(ret.split())}'")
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

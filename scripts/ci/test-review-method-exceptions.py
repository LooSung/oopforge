#!/usr/bin/env python3
"""Self-test for the METHOD_TOO_LONG match-table exception (Rust only; method_length.py docstring)."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from review.detectors import scan  # noqa: E402
from review.method_length import scan_methods  # noqa: E402
from review.model import METHOD_TOO_LONG, RuleCatalog  # noqa: E402

FAILURES = []
ARMS = "".join(f"            Op::A{i} => \"a{i}\",\n" for i in range(30))


def check(name, ok):
    print(f"  [{'PASS' if ok else 'FAIL'}] {name}")
    if not ok:
        FAILURES.append(name)


def rust_fn(body, head="pub fn symbol(self) -> &'static str {"):
    return f"impl Op {{\n    {head}\n{body}    }}\n}}\n"


def table(arms=ARMS, before="", after="", open_line="        match self {\n"):
    return rust_fn(before + open_line + arms + "        }\n" + after)


def reported(text, path="src/op.rs"):
    return any(v.rule_id == METHOD_TOO_LONG for v in scan({path: text}, RuleCatalog.defaults()))


TABLES = {
    "30-arm table": table(),
    "one leading `use Op::*;`": table(before="        use Op::*;\n"),
    "one leading single-line `let`": table(before="        let op = self;\n", open_line="        match op {\n"),
    "trailing `;` after the match": table(after="        ;\n"),
    "two-line arms and a one-line block arm": table(
        ARMS + "            Op::Long => format!(\n                \"{}\", 1),\n            Op::Block => { \"b\" }\n"),
    "comments and blank lines between arms": table(ARMS.replace(",\n", ",\n\n            // why\n", 5)),
    "tuple scrutinee and nested one-line match in an arm": table(
        ARMS + "            Op::Nested => match 1 { 1 => \"one\", _ => \"other\" },\n",
        open_line="        match (self, 1) {\n"),
}
LOGIC = {
    "two statements before the match": table(before="        let a = 1;\n        let b = a;\n"),
    "a multi-line statement before the match": table(before="        let a = self\n            .clone();\n"),
    "code after the match": table(after="        ;\n        log();\n"),
    "an `Ok(match ..)` wrapper": rust_fn("        Ok(match self {\n" + ARMS + "        })\n"),
    "two matches": table(after="        match self {\n            _ => \"x\",\n        }\n"),
    "a multi-line scrutinee": table(open_line="        match (\n            self,\n        ) {\n"),
    "an arm of three lines": table(ARMS + "            Op::Wide => format!(\n                \"{}\",\n                1),\n"),
    "a block arm of three lines": table(ARMS + "            Op::Block => {\n                \"b\"\n            }\n"),
    "a pattern whose `=>` is on its third line": table(
        "            Op::B0\n            | Op::B1\n            | Op::B2 => \"b\",\n" + ARMS),
    "a comment line inside an arm makes it three lines": table(
        ARMS + "            Op::C =>\n                // why\n                \"c\",\n"),
    "a closure whose `|a, b|` splits at its comma": table(ARMS + "            Op::F => |a, b| a + b,\n"),
}


def test_tables_skipped():
    for name, text in TABLES.items():
        spans = scan_methods("src/op.rs", text)
        check(f"rs match table skipped: {name}", spans and spans[0].match_table and spans[0].length > 20
              and not reported(text))


def test_logic_reported():
    for name, text in LOGIC.items():
        check(f"rs long fn still reported: {name}", reported(text))


def test_twenty_line_rule_unchanged():
    def statements(count):
        return rust_fn("".join(f"        x += {i};\n" for i in range(count)), "fn run(mut x: u8) {")
    check("rs 21-line fn of statements reported, 20-line fn not",
          reported(statements(19)) and not reported(statements(18)))
    short = table("            Op::A => \"a\",\n")
    check("rs a short match fn is measured as before (not reported)", not reported(short))
    spans = scan_methods("src/op.rs", table())
    check("rs a table's span still runs from `fn` to its closing brace", (spans[0].start, spans[0].end) == (2, 35))
    check("rs test files and #[cfg(test)] modules are still not measured",
          not reported(table() + "\n#[cfg(test)]\nmod tests {\n" + rust_fn("".join(["        x;\n"] * 25)) + "}\n")
          and not reported(rust_fn("".join(["        x;\n"] * 25)), "src/op_tests.rs"))


def test_other_languages_unchanged():
    when = "class S {\n    fun name(op: Int): String {\n        return when (op) {\n" + "".join(
        f"            {i} -> \"a{i}\"\n" for i in range(30)) + "            else -> \"z\"\n        }\n    }\n}\n"
    switch = "export function name(op: number): string {\n  switch (op) {\n" + "".join(
        f"    case {i}: return 'a{i}';\n" for i in range(30)) + "  }\n  return 'z';\n}\n"
    java = "class S {\n    String name(int op) {\n        switch (op) {\n" + "".join(
        f"            case {i}: return \"a{i}\";\n" for i in range(30)) + "        }\n        return \"z\";\n    }\n}\n"
    check("kotlin when, typescript switch, and java switch tables are still reported",
          reported(when, "src/S.kt") and reported(switch, "src/name.ts") and reported(java, "src/S.java"))


def main():
    print("method-length exception self-test:")
    for test in (test_tables_skipped, test_logic_reported, test_twenty_line_rule_unchanged,
                 test_other_languages_unchanged):
        test()
    print("RESULT:", "PASS" if not FAILURES else f"FAIL ({FAILURES})")
    return 1 if FAILURES else 0


if __name__ == "__main__":
    sys.exit(main())

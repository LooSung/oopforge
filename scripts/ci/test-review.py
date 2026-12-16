#!/usr/bin/env python3
"""Self-test for the core domain-review behavior.

Proves the domain logic: unified-diff parsing, per-file detectors, and the
new-only + line-level admission in ReviewRun. Pure stdlib; run in CI.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from review import delivery, detectors  # noqa: E402
from review.changeset import parse_unified_diff  # noqa: E402
from review.model import (  # noqa: E402
    Changeset,
    CodeLocation,
    DOMAIN_FRAMEWORK_IMPORT,
    FILE_TOO_LONG,
    LineRange,
    METHOD_TOO_LONG,
    PUBLIC_MUTABLE_DOMAIN_FIELD,
    ReviewRun,
    RuleCatalog,
    Violation,
)

FAILURES = []


def check(name, ok):
    print(f"  [{'PASS' if ok else 'FAIL'}] {name}")
    if not ok:
        FAILURES.append(name)


def test_changeset_parse():
    diff = (
        "diff --git a/app/x.py b/app/x.py\n"
        "--- a/app/x.py\n"
        "+++ b/app/x.py\n"
        "@@ -0,0 +5,3 @@\n"
        "diff --git a/old.py b/old.py\n"
        "--- a/old.py\n"
        "+++ /dev/null\n"
        "@@ -1,2 +0,0 @@\n"
    )
    cs = parse_unified_diff(diff)
    check("changeset lists only added-side files", cs.files() == ["app/x.py"])
    check("changeset covers added range",
          cs.covers(CodeLocation("app/x.py", LineRange(5, 7))))
    check("changeset excludes untouched line",
          not cs.covers(CodeLocation("app/x.py", LineRange(1, 1))))


def test_file_length_detector():
    catalog = RuleCatalog.defaults()
    long_code = {"app/big.py": "\n".join(f"x = {i}" for i in range(350))}
    check("file-too-long fires >300",
          any(v.rule_id == FILE_TOO_LONG for v in detectors.scan(long_code, catalog)))
    short_code = {"app/ok.py": "\n".join(f"x = {i}" for i in range(10))}
    check("file-too-long silent <=300", detectors.scan(short_code, catalog) == [])


def test_import_detector():
    catalog = RuleCatalog.defaults()
    domain_fw = {"app/domain/order.py": "from sqlalchemy import Column\nx = 1\n"}
    dv = detectors.scan(domain_fw, catalog)
    check("domain framework import fires",
          any(v.rule_id == DOMAIN_FRAMEWORK_IMPORT for v in dv))
    check("domain framework import located on import line",
          dv and dv[0].location.lines.start == 1)
    non_domain_fw = {"app/adapter/repo.py": "from sqlalchemy import Column\n"}
    check("framework import outside domain is ignored",
          detectors.scan(non_domain_fw, catalog) == [])
    pydantic = {"app/domain/money.py": "from pydantic import BaseModel\n"}
    check("pydantic domain import fires",
          any(v.rule_id == DOMAIN_FRAMEWORK_IMPORT
              for v in detectors.scan(pydantic, catalog)))
    excluded = {"examples/x/app/domain/order.py": "from sqlalchemy import Column\n"}
    check("excluded path is skipped", detectors.scan(excluded, catalog) == [])


def test_python_method_detector():
    catalog = RuleCatalog.defaults()
    python_long = {
        "app/domain/order.py":
        "def place_order():\n" + "".join(f"    value_{i} = {i}\n" for i in range(20))
    }
    pv = detectors.scan(python_long, catalog)
    check("python method-too-long fires >20",
          any(v.rule_id == METHOD_TOO_LONG and v.magnitude == 21 for v in pv))


def test_java_method_detector():
    catalog = RuleCatalog.defaults()
    java_long = {
        "src/main/java/Order.java":
        "class Order {\n"
        "  void placeOrder() {\n"
        + "".join(f"    int value{i} = {i};\n" for i in range(19))
        + "  }\n}\n"
    }
    jv = detectors.scan(java_long, catalog)
    check("java method-too-long fires >20",
          any(v.rule_id == METHOD_TOO_LONG and v.magnitude == 21 for v in jv))


def test_java_method_noise():
    catalog = RuleCatalog.defaults()
    java_noise = {
        "src/main/java/Annotated.java":
        "class Annotated {\n"
        "  @Deprecated\n"
        "  public <T> void placeOrder(\n"
        "      T value\n"
        "  ) {\n"
        '    String braces = \"{}\";\n'
        "    // } ignored\n"
        + "".join(f"    int value{i} = {i};\n" for i in range(15))
        + "  }\n}\n"
    }
    nv = detectors.scan(java_noise, catalog)
    check("java scanner handles annotations and ignored braces",
          any(v.rule_id == METHOD_TOO_LONG for v in nv))


RS_SCOPED = (
    "pub struct Calculation {\n    pub(crate) result: f64,\n    pub(in crate) total: f64,\n    pub(in crate::domain) operand: f64,\n"
    "    pub(in crate::r#domain) label: u8,\n    pub(self) seen: bool,\n    pub(super) note: u8,\n    pub(in self::super) tag: u8,\n}\n"
    "pub struct CalculationId(pub(crate) fn() -> u8, pub(super) u8);\n"
    "mod inner {\n    pub struct Inner { pub(super) n: u8 }\n}\n"
)
RS_CRATE_WIDE = {"Calculation.result", "Calculation.total", "CalculationId.0"}
RS_MALFORMED = "pub struct Bad { pub(in crate::service) sibling: u8, pub(in super::super) above_root: u8 }\npub struct Cut(pub(in) u8);\n"


def _rust_fields(path, text=RS_SCOPED):
    found = detectors.scan({path: text}, RuleCatalog.defaults())
    return {v.subject_key.split("field:")[1] for v in found if v.rule_id == PUBLIC_MUTABLE_DOMAIN_FIELD}


def test_rust_crate_visibility():
    root = RS_CRATE_WIDE | {"Calculation.note", "Calculation.tag", "CalculationId.1"}
    check("rs layered domain.rs / domain/mod.rs: pub(crate), pub(in crate), pub(super), pub(in self::super) reported",
          _rust_fields("calc/src/domain.rs") == root and _rust_fields("calc/src/domain/mod.rs") == root)
    check("rs layered domain/x.rs: pub(super), pub(in self::super), crate::domain, crate::r#domain, inline mod not reported",
          _rust_fields("calc/src/domain/calculation.rs") == RS_CRATE_WIDE)
    check("rs layered domain/x.rs: pub(in super::super) reaches the crate root",
          _rust_fields("calc/src/domain/x.rs", "pub struct S { pub(in super::super) up: u8 }\n") == {"S.up"})
    check("rs malformed input (non-ancestor path, parent above the root, bare `in`) is not reported",
          _rust_fields("calc/src/domain.rs", RS_MALFORMED) == set() == _rust_fields("crates/domain/src/x.rs", RS_MALFORMED))
    check("rs macro token tree in a field type is not a visibility", _rust_fields(
        "calc/src/domain.rs", "macro_rules! ty { ($v:vis) => { u8 } }\npub struct S(ty!(pub(crate)));\n") == set())
    check("rs hexagonal domain crate keeps pub(crate) inside the domain",
          _rust_fields("crates/domain/src/domain.rs") == set() == _rust_fields("crates/domain/src/domain/x.rs"))


def _rust_admitted(base, head, changeset):
    run = ReviewRun.open("base", "head", changeset)
    run.assess(*(detectors.scan({"src/domain.rs": text}, RuleCatalog.defaults()) for text in (head, base)))
    return [f.location.lines.start for f in run.findings()]


def test_rust_visibility_diff():
    crate = "pub struct A(pub(crate) u8);\npub struct B { pub(crate) x: u8 }\n"
    public = "pub struct A(pub u8);\npub struct B { pub x: u8 }\n"
    both = Changeset({"src/domain.rs": [LineRange(1, 2)]})
    check("rs layered pub(crate) widened to pub is new", _rust_admitted(crate, public, both) == [1, 2])
    check("rs narrowing and unchanged visibility stay silent",
          _rust_admitted(public, crate, both) == [] == _rust_admitted(crate, crate, both))
    added = parse_unified_diff("+++ b/src/domain.rs\n@@ -1,0 +2 @@\n")
    check("rs visibility-only line added above the field is admitted at its line",
          _rust_admitted("pub struct A {\n    x: u8,\n}\n", "pub struct A {\n    pub(crate)\n    x: u8,\n}\n", added) == [2])
    middle = parse_unified_diff("+++ b/src/domain.rs\n@@ -2 +2 @@\n")
    check("rs tuple restriction changed only on its middle line is admitted",
          _rust_admitted("pub struct S(pub(\n    self\n) u8);\n", "pub struct S(pub(\n    crate\n) u8);\n", middle) == [1])


def test_rust_sibling_inline_modules():
    mods = "pub mod {0} {{ pub struct S {{ pub{1} n: u8 }} pub struct T(pub{1} u8); }}\n"
    crate = mods.format("a", "(crate)") + mods.format("b", "(crate)")
    widened = mods.format("a", "") + mods.format("b", "(crate)")
    check("rs widening only the first of two same-named sibling structs is new, named and tuple",
          _rust_admitted(crate, widened, Changeset({"src/domain.rs": [LineRange(1, 2)]})) == [1, 1])


def _violation(rule=FILE_TOO_LONG, path="app/big.py", start=1, end=350,
               subject="app/big.py", magnitude=None):
    return Violation(rule, CodeLocation(path, LineRange(start, end)),
                     subject, "msg", magnitude)


def test_new_only_and_line_level():
    changeset = Changeset({"app/big.py": [LineRange(1, 350)]})
    run = ReviewRun.open("base", "head", changeset)
    run.assess([_violation()], [])
    check("new violation on changed lines is admitted", len(run.findings()) == 1)
    run = ReviewRun.open("base", "head", changeset)
    run.assess([_violation()], [_violation()])
    check("pre-existing violation stays silent", run.findings() == [])
    untouched = Changeset({"other.py": [LineRange(1, 5)]})
    run = ReviewRun.open("base", "head", untouched)
    run.assess([_violation()], [])
    check("violation off changed lines is not reported", run.findings() == [])


def test_line_shift_and_worsening():
    changeset = Changeset({"app/big.py": [LineRange(1, 350)]})
    run = ReviewRun.open("base", "head", changeset)
    run.assess([_violation(start=1, end=360)], [_violation(start=1, end=350)])
    check("subject match survives line shift", run.findings() == [])
    method_changes = Changeset({"app/order.py": [LineRange(25, 26)]})
    head = _violation(METHOD_TOO_LONG, "app/order.py", 1, 26,
                      "app/order.py::place_order", 26)
    base = _violation(METHOD_TOO_LONG, "app/order.py", 1, 24,
                      "app/order.py::place_order", 24)
    run = ReviewRun.open("base", "head", method_changes)
    run.assess([head], [base])
    check("worsened method violation is admitted", len(run.findings()) == 1)

    run = ReviewRun.open("base", "head", method_changes)
    run.assess([base], [base])
    check("unchanged method violation stays silent", run.findings() == [])
    run = ReviewRun.open("base", "head", changeset)
    run.assess([_violation()], [])
    check("verdict is neutral even with findings", run.verdict().status == "NEUTRAL")


def test_delivery():
    changeset = Changeset({"app/big.py": [LineRange(1, 350)]})
    run = ReviewRun.open("base", "head", changeset)
    run.assess([_violation()], [])
    report = run.summarize()
    md = delivery.summary_markdown(report)
    check("summary carries idempotent marker", delivery.COMMENT_MARKER in md)
    check("summary lists the finding", "FILE_TOO_LONG" in md)

    clean = ReviewRun.open("base", "head", changeset).summarize()
    check("clean summary says no violations",
          "No new or worsened hard-rule violations" in delivery.summary_markdown(clean))

    payload = delivery.machine_findings(report)
    check("machine schema is versioned", payload["schema"] == "domainforge.domain-review.v1")
    check("machine findings count matches", len(payload["findings"]) == 1)


def main():
    print("domain-review self-test:")
    test_changeset_parse()
    test_file_length_detector()
    test_import_detector()
    test_python_method_detector()
    test_java_method_detector()
    test_java_method_noise()
    test_rust_crate_visibility()
    test_rust_visibility_diff()
    test_rust_sibling_inline_modules()
    test_new_only_and_line_level()
    test_line_shift_and_worsening()
    test_delivery()
    print("RESULT:", "PASS" if not FAILURES else f"FAIL ({FAILURES})")
    return 1 if FAILURES else 0


if __name__ == "__main__":
    sys.exit(main())

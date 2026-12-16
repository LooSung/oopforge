#!/usr/bin/env python3
"""Self-test for extended domain-review detectors and delivery."""
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from review import delivery  # noqa: E402
from review.archlint_adapter import parse_messages, select_modes  # noqa: E402
from review.detectors import scan  # noqa: E402
from review.method_length import scan_methods  # noqa: E402
from review.model import (  # noqa: E402
    ARCHLINT_CONTROLLER_REPOSITORY,
    ARCHLINT_FLAT_PACKAGE,
    Changeset,
    CodeLocation,
    LineRange,
    PUBLIC_MUTABLE_DOMAIN_FIELD,
    ReviewRun,
    RuleCatalog,
    SCOPE_FILE,
    Violation,
)

FAILURES = []


def check(name, ok):
    print(f"  [{'PASS' if ok else 'FAIL'}] {name}")
    if not ok:
        FAILURES.append(name)


def test_public_mutable_python():
    catalog = RuleCatalog.defaults()
    leaking = {
        "app/domain/order.py":
        "@dataclass\n"
        "class Order:\n"
        "    voided_at: datetime | None = None\n"
    }
    found = scan(leaking, catalog)
    check("constructor-only public dataclass field fires",
          any(v.rule_id == PUBLIC_MUTABLE_DOMAIN_FIELD for v in found))
    frozen = {
        "app/domain/order.py":
        "@dataclass(frozen=True)\n"
        "class Money:\n"
        "    amount: int\n"
        "    def add(self, now):\n"
        "        return Money(self.amount)\n"
    }
    check("frozen dataclass stays silent", scan(frozen, catalog) == [])


def test_presentation_repository():
    catalog = RuleCatalog.defaults()
    files = {
        "app/presentation/router.py":
        "from app.infrastructure.repository import OrderRepository\n"
    }
    found = scan(files, catalog)
    check("presentation repository import uses canonical boundary ID",
          any(v.rule_id == ARCHLINT_CONTROLLER_REPOSITORY for v in found))
    tests = {
        "tests/app/presentation/router.py":
        "from app.infrastructure.repository import OrderRepository\n"
    }
    check("presentation detector excludes test files", scan(tests, catalog) == [])


def test_file_level_admission():
    changeset = Changeset({"app/router.py": [LineRange(20, 40)]})
    run = ReviewRun.open("base", "head", changeset)
    head = Violation(
        ARCHLINT_CONTROLLER_REPOSITORY,
        CodeLocation("app/router.py", LineRange(1, 1)),
        "app/router.py::ARCHLINT_CONTROLLER_REPOSITORY",
        "L2 router->repository: app/router.py imports repository directly",
        scope=SCOPE_FILE,
    )
    run.assess([head], [])
    check("file-level finding on a changed file is admitted", len(run.findings()) == 1)
    other = Changeset({"app/service.py": [LineRange(1, 5)]})
    run = ReviewRun.open("base", "head", other)
    run.assess([head], [])
    check("file-level finding off the changeset stays silent", run.findings() == [])


def test_archlint_parse_and_modes():
    catalog = RuleCatalog.defaults()
    messages = [
        "L1 flat-package: order mixes layers ['Controller', 'Service'] in one folder",
        "L2 router->repository: app/router.py imports repository directly",
    ]
    parsed = parse_messages(messages, catalog)
    check("archlint parser keeps flat-package",
          any(v.rule_id == ARCHLINT_FLAT_PACKAGE for v in parsed))
    check("archlint parser keeps controller-repository",
          any(v.rule_id == ARCHLINT_CONTROLLER_REPOSITORY for v in parsed))
    with tempfile.TemporaryDirectory() as tmp:
        os.makedirs(os.path.join(tmp, "app", "domain"))
        open(os.path.join(tmp, "app", "domain", "model.py"), "w").write("x = 1\n")
        check("hexagonal tree skips layered and cqrs",
              select_modes(tmp, catalog) == [])
        os.makedirs(os.path.join(tmp, "app", "router"))
        open(os.path.join(tmp, "app", "router", "api.py"), "w").write("x = 1\n")
        check("router folder enables layered",
              "layered" in select_modes(tmp, catalog))


def test_correction_delivery():
    changeset = Changeset({"app/domain/order.py": [LineRange(3, 3)]})
    run = ReviewRun.open("base", "head", changeset)
    run.assess([
        Violation(
            PUBLIC_MUTABLE_DOMAIN_FIELD,
            CodeLocation("app/domain/order.py", LineRange(3, 3)),
            "app/domain/order.py::field:voided_at",
            "domain field 'voided_at' is public",
        )
    ], [])
    report = run.summarize()
    prompt = delivery.correction_prompt(report)
    payload = delivery.machine_findings(report)
    check("correction prompt lists the rule", "PUBLIC_MUTABLE_DOMAIN_FIELD" in prompt)
    check("machine JSON marks correction needed", payload["correction"]["needed"] is True)
    check("summary asks the agent to correct", "Agent correction" in delivery.summary_markdown(report))


KOTLIN_DOMAIN = (
    "package x.domain\n\nimport org.springframework.stereotype.Component\n\n"
    "class Order(var total: Int, val id: String, private var hidden: Int) {\n"
    "    var status: String = \"new\"\n"
    "    var guarded: Int = 0\n        private set\n"
    "    private var secret = 1\n"
    "    fun pay() {\n        var local = 1\n        listOf(1).forEach { var inLambda = it }\n    }\n"
    "}\n"
)


def _rules(files):
    return {(v.rule_id, v.subject_key.rsplit(":", 1)[-1]) for v in scan(files, RuleCatalog.defaults())}


def test_kotlin_detectors():
    found = _rules({"src/x/domain/Order.kt": KOTLIN_DOMAIN})
    fields = {name for rule, name in found if rule == PUBLIC_MUTABLE_DOMAIN_FIELD}
    check("kotlin constructor var is public mutable", "total" in fields)
    check("kotlin body var without private set is public mutable", "status" in fields)
    check("kotlin private set / private var / locals are not reported",
          not fields & {"guarded", "hidden", "secret", "local", "inLambda"})
    check("kotlin domain framework import reported",
          any(rule == "DOMAIN_FRAMEWORK_IMPORT" for rule, _ in found))
    presentation = _rules({"src/x/presentation/Api.kt": "import x.repository.OrderRepository\n"})
    check("kotlin presentation repository import reported",
          any(rule == ARCHLINT_CONTROLLER_REPOSITORY for rule, _ in presentation))
    block = "class S {\n    fun run(): Int {\n" + "        val x = 1\n" * 25 + "        return 1\n    }\n}\n"
    expr = "class S {\n    fun run(): Int =\n" + "        1 +\n" * 25 + "            1\n\n    fun next() = 2\n}\n"
    long_keys = {v.subject_key for v in scan({"src/x/app/Block.kt": block, "src/x/app/Expr.kt": expr},
                                             RuleCatalog.defaults()) if v.rule_id == "METHOD_TOO_LONG"}
    check("kotlin long block body reported", "src/x/app/Block.kt::run/0" in long_keys)
    check("kotlin long expression body reported, short one not",
          "src/x/app/Expr.kt::run/0" in long_keys and "src/x/app/Expr.kt::next/0" not in long_keys)


TS_DOMAIN = (
    "import { z } from 'zod';\nimport { Injectable } from '@nestjs/common';\n"
    "import { IsNumber } from 'class-validator';\nimport { Type } from 'class-transformer';\n\n"
    "export class Order {\n  total = 0;\n  @IsNumber() @Type(() => Number) amount!: number;\n"
    "  @IsNumber()\n  private hiddenAmount = 0;\n  readonly id: string;\n  private secret = 1;\n  #hidden = 2;\n\n"
    "  private constructor(public owner: string, readonly code: string, private x: number) {\n"
    "    this.id = 'a';\n  }\n\n"
    "  static create(): Order {\n    let local = 1;\n    const label = `class ${local} { total = 1 }`;\n"
    "    return new Order('o', label, local);\n  }\n}\n"
)


def test_typescript_detectors():
    found = _rules({"src/order/domain/order.ts": TS_DOMAIN, "src/ui/Widget.tsx": "import 'react';\n" * 301})
    fields = {name for rule, name in found if rule == PUBLIC_MUTABLE_DOMAIN_FIELD}
    check("ts public, decorated, and constructor fields are mutable", {"total", "amount", "owner"} <= fields)
    check("ts readonly / private / #private / locals are not reported",
          not fields & {"id", "secret", "hidden", "hiddenAmount", "code", "x", "local", "label"})
    for pkg in ("zod", "@nestjs/common", "class-validator", "class-transformer"):
        check(f"ts domain {pkg} import reported", ("DOMAIN_FRAMEWORK_IMPORT", pkg) in found)
    check("tsx files are left to Compforge", not any("Widget.tsx" in name for _, name in found))
    long_fn = "export function run(a: number): number {\n" + "  a += 1;\n" * 25 + "  return a;\n}\n"
    keys = {v.subject_key for v in scan({"src/x/run.ts": long_fn}, RuleCatalog.defaults())}
    check("ts long function reported", "src/x/run.ts::run/1" in keys)


RS_DOMAIN = (
    "//! Order aggregate; never use axum::Router here.\n"
    "use std::fmt;\nuse crate::domain::money::Money;\nuse thiserror::Error;\nuse uuid::Uuid;\n"
    "use serde::{Deserialize, Serialize};\nuse tokio::sync::Mutex;\nuse tracing::info;\n\n"
    "#[derive(Debug, Clone, utoipa::ToSchema)]\npub struct Order {\n    pub total: i64,\n"
    "    pub(crate) status: Status,\n    id: OrderId,\n    pub r#type: Kind,\n}\n\n"
    "pub struct Money(pub i64, String);\npub struct OrderId(Uuid);\npub struct Marker;\n"
    "pub struct Pair { pub left: i32, right: i32 }\n\n"
    "impl Order {\n    pub fn total(&self) -> i64 {\n        let _label = \"pub fake: i32, use hyper::Body;\";\n"
    "        let _brace = '{';\n        self.total\n    }\n}\n\n"
    "#[cfg(test)]\nmod tests {\n    use sqlx::PgPool;\n    struct Fake { pub seen: i32 }\n}\n"
)
RS_SERVICE = (
    "pub trait Repo {\n    fn save(&self, o: &Order) -> Result<(), E>;\n}\n\n"
    "impl Service {\n    pub async fn run<'a>(\n        &self,\n        name: &'a str,\n    ) -> Result<OrderId, E> {\n"
    "        let _open = '{';\n        let _raw = r#\"}}\"#;\n" + "        x += 1;\n" * 25 + "        Ok(id)\n    }\n\n"
    "    fn short(&self) -> char {\n        '}'\n    }\n}\n\n"
    "#[cfg(test)]\nmod tests {\n    fn long_test() {\n" + "        x;\n" * 25 + "    }\n}\n"
)


def test_rust_detectors():
    found = _rules({"src/domain/order.rs": RS_DOMAIN})
    fields = {name for rule, name in found if rule == PUBLIC_MUTABLE_DOMAIN_FIELD}
    check("rs pub, layered pub(crate), raw-identifier, and tuple fields are reported",
          {"Order.total", "Order.status", "Order.type", "Money.0", "Pair.left"} <= fields)
    check("rs private/test-module/string fields not reported", not fields & {"Order.id", "Pair.right", "Money.1", "OrderId.0", "Fake.seen"})
    imports = {name for rule, name in found if rule == "DOMAIN_FRAMEWORK_IMPORT"}
    check("rs domain serde, tokio, tracing, and derive-path utoipa reported",
          {"serde", "tokio", "tracing", "utoipa"} <= imports)
    check("rs std, crate, thiserror, uuid, comment, string, and test module not reported",
          not imports & {"std", "crate", "thiserror", "uuid", "axum", "hyper", "sqlx"})


def test_rust_paths():
    other = _rules({"domain/src/money.rs": "use async_trait::async_trait;\n",
                    "src/domain.rs": "pub struct Id(pub u64);\n", "src/service/a.rs": "use axum::Json;\n"})
    check("rs domain crate and domain.rs module root are domain files",
          ("DOMAIN_FRAMEWORK_IMPORT", "async_trait") in other and (PUBLIC_MUTABLE_DOMAIN_FIELD, "Id.0") in other)
    check("rs framework import outside domain is ignored", ("DOMAIN_FRAMEWORK_IMPORT", "axum") not in other)
    tests = _rules({"src/domain/tests.rs": "use tokio::runtime::Runtime;\n",
                    "src/domain/fixtures.rs": "//! Fixtures.\n#![cfg(test)]\nuse sqlx::PgPool;\n",
                    "src/service/order_tests.rs": "fn long() {\n" + "    x;\n" * 25 + "}\n"})
    check("rs tests.rs, *_tests.rs, and #![cfg(test)] files are not scanned", tests == set())


def test_rust_method_length():
    spans = {m.name: (m.start, m.end) for m in scan_methods("src/service/s.rs", RS_SERVICE)}
    lines = RS_SERVICE.splitlines()
    run_end = lines.index("        Ok(id)") + 2
    check("rs fn span skips lifetimes, braces in chars and raw strings", spans.get("run/2") == (6, run_end))
    check("rs bodiless trait fn and test-module fn are not measured",
          "save/2" not in spans and "long_test/0" not in spans and "short/1" in spans)
    keys = {v.subject_key for v in scan({"src/service/s.rs": RS_SERVICE}, RuleCatalog.defaults())}
    check("rs long fn reported, short fn not", "src/service/s.rs::run/2" in keys
          and "src/service/s.rs::short/1" not in keys)
    with tempfile.TemporaryDirectory() as tmp:
        os.makedirs(os.path.join(tmp, "application", "src"))
        open(os.path.join(tmp, "application", "src", "place_order_command_service.rs"), "w").write("\n")
        check("rs command service enables cqrs review", select_modes(tmp, RuleCatalog.defaults()) == ["cqrs"])



RS_R1_DOMAIN = (
    "pub fn height(tower: f64) -> f64 {\n    let h = tower;\n    h + (tower as i64) as f64\n}\n"
    "use ::axum::Router;\n#[derive(::serde::Serialize)]\nstruct Wire;\nuse axum_extra::TypedHeader;\n"
    "use tracing_subscriber::fmt;\n/* outer /* inner */\nuse hyper::Body;\npub struct Hidden { pub x: i32 }\n*/\n"
    "pub struct Pricing<F: Fn(f64) -> f64> { pub rate: f64, rule: F }\npub struct Range(pub (i64, i64));\n"
    "pub struct Scoped(pub(crate) i64, pub(in crate::domain) i64);\npub struct A { pub id: u64 }\npub struct B { pub id: u64 }\n"
)
RS_DIGEST = "pub fn digest(input: &[u8]) -> [u8; 32] {\n" + "    x;\n" * 26 + "}\n"


def test_rust_review_fixes():
    found = _rules({"src/domain/cell.rs": RS_R1_DOMAIN, "src/service/hash.rs": RS_DIGEST})
    imports = {name for rule, name in found if rule == "DOMAIN_FRAMEWORK_IMPORT"}
    check("rs leading ::, axum_extra, tracing_subscriber reported; local `tower` and nested comment not",
          imports == {"axum", "serde", "axum_extra", "tracing_subscriber"})
    fields = {name for rule, name in found if rule == PUBLIC_MUTABLE_DOMAIN_FIELD}
    check("rs Fn-bound struct, tuple-typed pub field, same field in two structs, layered pub(crate) tuple reported",
          fields == {"Pricing.rate", "Range.0", "Scoped.0", "A.id", "B.id"})
    check("rs fn returning [u8; 32] is measured", ("METHOD_TOO_LONG", "digest/1") in found)
    presentation = scan({"src/presentation/orders.rs": "use crate::repository::OrderRepository;\nuse crate::{repository::Repo};\n"
                         "fn f(repository: R) {\n    crate::repository::Repo::save(repository);\n}\n"}, RuleCatalog.defaults())
    check("rs presentation use, grouped use, and inline repository path reported, parameter not",
          [(v.rule_id, v.location.lines.start) for v in presentation] == [(ARCHLINT_CONTROLLER_REPOSITORY, n) for n in (1, 2, 4)])


def main():
    print("extended domain-review self-test:")
    test_public_mutable_python()
    test_presentation_repository()
    test_file_level_admission()
    test_archlint_parse_and_modes()
    test_correction_delivery()
    test_kotlin_detectors()
    test_typescript_detectors()
    test_rust_detectors()
    test_rust_paths()
    test_rust_method_length()
    test_rust_review_fixes()
    print("RESULT:", "PASS" if not FAILURES else f"FAIL ({FAILURES})")
    return 1 if FAILURES else 0


if __name__ == "__main__":
    sys.exit(main())

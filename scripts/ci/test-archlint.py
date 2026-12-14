#!/usr/bin/env python3
"""Self-test for archlint.py using isolated passing and failing fixtures."""
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import archlint  # noqa: E402

FAILURES = []


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as fh:
        fh.write(text)


def expect(name, mode, root, want_violations):
    got = bool(archlint.lint(mode, root))
    ok = got == want_violations
    print(f"  [{'PASS' if ok else 'FAIL'}] {name}: violations={got} expected={want_violations}")
    if not ok:
        FAILURES.append(name)


def expect_exact(name, mode, root, want):
    got = sorted(archlint.lint(mode, root))
    ok = got == sorted(want)
    print(f"  [{'PASS' if ok else 'FAIL'}] {name}: {len(got)} violations, expected {len(want)}")
    if not ok:
        FAILURES.append(name)
        print("    got:", got)


def build_fixtures(base):
    for layer, cls in [("controller", "OrderController"), ("service", "OrderService"),
                       ("repository", "OrderRepository"), ("domain", "Order")]:
        write(f"{base}/good/order/{layer}/{cls}.java", f"package order.{layer}; public class {cls} {{}}")
    write(f"{base}/flat/order/OrderController.java",
          "package order; import order.OrderRepository; public class OrderController { OrderRepository r; }")
    write(f"{base}/flat/order/OrderService.java", "package order; public class OrderService {}")
    write(f"{base}/flat/order/OrderRepository.java", "package order; public interface OrderRepository {}")
    write(f"{base}/cqrs_good/order/service/OrderCommandService.java",
          "package order.service; public class OrderCommandService { public OrderId place(Req r){ return id; } }")
    write(f"{base}/cqrs_good/order/service/OrderQueryService.java",
          "package order.service; public class OrderQueryService { public OrderSummary get(String id){ return s; } }")
    write(f"{base}/cqrs_bad/order/service/OrderQueryService.java",
          "package order.service; public class OrderQueryService { public void save(OrderSummary s){} }")
    write(f"{base}/cqrs_bad/order/service/OrderCommandService.java",
          "package order.service; public class OrderCommandService { public OrderResponse place(Req r){ return resp; } }")
    write(f"{base}/py_good/calc/router/command_router.py", "from calc.service.command_service import S\n")
    write(f"{base}/py_good/calc/service/command_service.py",
          "class CalculateCommandService:\n    def calculate(self, a: float, b: float) -> str:\n        return 'id'\n")
    write(f"{base}/py_good/calc/service/query_service.py",
          "class HistoryQueryService:\n    def list_recent(self, limit: int) -> list:\n        return []\n")
    write(f"{base}/py_flat/calc/router.py", "from calc.repository import R\n")
    write(f"{base}/py_flat/calc/service.py", "class S: pass\n")
    write(f"{base}/py_cqrs_bad/calc/service/query_service.py",
          "class HistoryQueryService:\n    def bad(self):\n        self.repo.save(x)\n")
    write(f"{base}/py_cqrs_bad/calc/service/command_service.py",
          "class CalculateCommandService:\n    def calculate(self) -> HistorySummary:\n        return s\n")


def build_kotlin_layered_fixtures(base):
    for layer, cls in [("controller", "OrderController"), ("service", "OrderService"),
                       ("repository", "OrderRepository"), ("domain", "Order")]:
        write(f"{base}/kt_good/order/{layer}/{cls}.kt", f"package order.{layer}\n\nclass {cls}\n")
    write(f"{base}/kt_flat/order/OrderController.kt",
          "package order\n\nclass OrderController(private val repository: OrderRepository)\n")
    write(f"{base}/kt_flat/order/OrderService.kt", "package order\n\nclass OrderService\n")
    write(f"{base}/kt_flat/order/OrderRepository.kt", "package order\n\ninterface OrderRepository\n")
    write(f"{base}/kt_controller_repo/order/controller/OrderController.kt",
          "package order.controller\n\nclass OrderController(private val orders: Repository<Order, Long>)\n")


def build_kotlin_cqrs_fixtures(base):
    write(f"{base}/kt_cqrs_good/order/service/OrderCommandService.kt",
          "class OrderCommandService {\n    fun place(r: Req): OrderId {\n        return id\n    }\n\n"
          "    private fun helper() = 1\n}\n")
    write(f"{base}/kt_cqrs_good/order/service/OrderQueryService.kt",
          "class OrderQueryService {\n    fun get(id: String): OrderSummary = repo.find(id)\n}\n")
    write(f"{base}/kt_cqrs_bad_query/order/service/OrderQueryService.kt",
          "class OrderQueryService {\n    fun get(s: OrderSummary) {\n        repo.save(s)\n    }\n}\n")
    write(f"{base}/kt_cqrs_bad_command/order/service/OrderCommandService.kt",
          "class OrderCommandService {\n    fun place(r: Req): List<OrderSummary> {\n        return s\n    }\n}\n")
    write(f"{base}/kt_cqrs_implicit/order/service/OrderCommandService.kt",
          "class OrderCommandService {\n    fun place(r: Req) = repo.next()\n}\n")


def build_mixed_fixtures(base):
    for layer, cls in [("controller", "OrderController"), ("service", "OrderService")]:
        write(f"{base}/mixed_good/order/{layer}/{cls}.java", f"package order.{layer}; public class {cls} {{}}")
        write(f"{base}/mixed_good/billing/{layer}/Bill{cls[5:]}.kt", f"package billing.{layer}\n\nclass Bill{cls[5:]}\n")
    write(f"{base}/mixed_bad/order/controller/OrderController.java",
          "package order.controller; public class OrderController {}")
    write(f"{base}/mixed_bad/billing/BillController.kt", "package billing\n\nclass BillController\n")
    write(f"{base}/mixed_bad/billing/BillService.kt", "package billing\n\nclass BillService\n")


def build_typescript_layered_fixtures(base):
    for layer, f in [("controller", "order.controller"), ("service", "order.service"),
                     ("repository", "order.repository"), ("domain", "order")]:
        write(f"{base}/ts_good/src/order/{layer}/{f}.ts", "export {};\n")
    write(f"{base}/ts_good/src/order/order.module.ts",
          "import { OrderController } from './controller/order.controller.js';\n"
          "import { OrderRepository } from './repository/order.repository.js';\n")
    write(f"{base}/ts_good/src/order/controller/order.controller.spec.ts",
          "import { OrderRepository } from '../repository/order.repository.js';\n")
    write(f"{base}/ts_good/test/order.e2e-spec.ts", "export {};\n")
    for skipped in ("node_modules/pkg", "dist/order"):
        write(f"{base}/ts_good/{skipped}/a.controller.ts", "export {};\n")
        write(f"{base}/ts_good/{skipped}/a.service.ts", "export {};\n")
    write(f"{base}/ts_flat/src/order/order.controller.ts", "export {};\n")
    write(f"{base}/ts_flat/src/order/order.service.ts", "export {};\n")
    write(f"{base}/ts_controller_repo/src/order/controller/order.controller.ts",
          "import { OrderRepository } from '../repository/order.repository.js';\n")


def build_typescript_cqrs_fixtures(base):
    cmd = f"{base}/{{}}/src/order/application/command/place-order-command.service.ts"
    query = f"{base}/{{}}/src/order/application/query/order-query.service.ts"
    write(cmd.format("ts_cqrs_good"),
          "export class PlaceOrderCommandService {\n  place(c: Cmd): OrderId {\n    return id;\n  }\n"
          "  private helper() {\n    return 1;\n  }\n}\n")
    write(cmd.format("ts_cqrs_good").replace(".service.ts", ".service.spec.ts"),
          "function build() {\n  return 1;\n}\n")
    write(query.format("ts_cqrs_good"),
          "export class OrderQueryService {\n  list(): ReadonlyArray<OrderSummary> {\n    return [];\n  }\n}\n")
    write(query.format("ts_cqrs_bad_query"),
          "export class OrderQueryService {\n  list(): void {\n    this.repo.save(x);\n  }\n}\n")
    write(cmd.format("ts_cqrs_bad_command"),
          "export class PlaceOrderCommandService {\n  place(c: Cmd): Promise<OrderSummary> {\n    return s;\n  }\n}\n")
    write(cmd.format("ts_cqrs_implicit"),
          "export class PlaceOrderCommandService {\n  async place(c: Cmd) {\n    return id;\n  }\n}\n")
    write(f"{base}/ts_cqrs_camel/src/order/application/command/placeOrderCommandService.ts",
          "export class PlaceOrderCommandService {\n  async place(c: Cmd) {\n    return id;\n  }\n}\n")


RS_TEST_MODULE = "\n#[cfg(test)]\nmod tests {\n    use crate::repository::InMemoryOrders;\n    fn fake() {}\n}\n"
RS_NOISE = ("// crate::repository::OrderRepository is reached through the service\n"
            "fn noise<'a>(x: &'a str, y: &'a str) -> char {\n"
            "    let _s = r#\"crate::repository::X { ( \"#;\n    let _t = \"super::repository\";\n    '{'\n}\n"
            "/* outer /* inner */ crate::repository::X */\n"
            "fn field(s: State) {\n    let repository = s.repository;\n    save(repository, 1);\n}\n")


def build_rust_layered_fixtures(base):
    good = f"{base}/rs_good/src"
    write(f"{good}/controller.rs", "pub mod order_controller;\n")
    write(f"{good}/controller/order_controller.rs",
          "use crate::service::OrderService;\n" + RS_NOISE + RS_TEST_MODULE)
    write(f"{good}/controller/tests.rs", "use crate::repository::InMemoryOrders;\n")
    for layer in ("service", "repository", "domain"):
        write(f"{good}/{layer}/mod.rs", f"pub mod order_{layer};\n")
        write(f"{good}/{layer}/order_{layer}.rs", "use crate::repository::OrderRepository;\n")
    write(f"{base}/rs_good/tests/api.rs", "use my_app::repository::OrderRepository;\n")
    write(f"{base}/rs_good/target/debug/build/order_controller.rs", "use crate::repository::X;\n")


def build_rust_violation_fixtures(base):
    bad = f"{base}/rs_controller_repo/src/controller"
    write(f"{bad}/mod.rs", "pub mod order_controller;\n")
    write(f"{bad}/order_controller.rs",
          "use crate::{\n    repository::OrderRepository,\n    service::OrderService,\n};\n")
    write(f"{bad}/health_controller.rs", "use super::super::repository::Pool;\n")
    write(f"{bad}/admin_controller.rs", "use my_app::repository::OrderRepository;\n")
    write(f"{bad}/status_controller.rs", "fn f(r: &crate::repository::Orders) {}\n")
    write(f"{bad}/alias_controller.rs", "use crate::{repository as repo};\npub fn post() {\n    repo::save();\n}\n")
    write(f"{bad}/clean_controller.rs", RS_NOISE + RS_TEST_MODULE)
    write(f"{bad}/order_controller_test.rs", "use crate::repository::X;\n")
    write(f"{bad}/fixtures.rs", "//! Test fixtures.\n#![cfg(test)]\nuse crate::repository::X;\n")
    for layer in ("controller", "service", "repository", "domain"):
        write(f"{base}/rs_flat/src/{layer}.rs", "pub struct X;\n")
    write(f"{base}/rs_flat/src/order/order_controller.rs", "pub struct X;\n")
    write(f"{base}/rs_flat/src/order/order_service.rs", "pub struct X;\n")


RS_COMMAND = (
    "pub trait OrderRepository: Send + Sync {\n    fn save(&self, o: &Order) -> Result<(), RepoError>;\n}\n\n"
    "impl<R: OrderRepository> PlaceOrderCommandService<R> {\n"
    "    pub async fn place(\n        &self,\n        c: PlaceOrder,\n    ) -> Result<OrderId, PlaceOrderError> {\n"
    "        self.repo.save(&order)?;\n        Ok(id)\n    }\n\n    pub fn reset(&self) {}\n\n"
    "    fn summary(&self) -> OrderSummary {\n        todo!()\n    }\n}\n\n"
    "impl PlaceOrderUseCase for PlaceOrderCommandService<Repo> {\n"
    "    async fn execute(&self, c: PlaceOrder) -> Result<OrderId, PlaceOrderError> {\n"
    "        fn nested() -> OrderSummary {\n            todo!()\n        }\n        todo!()\n    }\n}\n\n"
    "impl PlaceOrderCommandService where for<'a> &'a Self: Send {\n    fn helper(&self) -> OrderView {\n        todo!()\n    }\n}\n"
    "\n#[cfg(test)]\nmod tests {\n    pub fn view() -> OrderView {\n        todo!()\n    }\n}\n"
)
RS_QUERY = (
    "// Never call save( here.\nimpl OrderQueryService {\n"
    "    pub async fn get(&self, id: OrderId) -> Result<OrderView, QueryError> {\n        self.reader.find(id)\n    }\n}\n"
    "\n#[cfg(test)]\nmod tests {\n    fn fake(&mut self) {\n        repo.save(x);\n    }\n}\n"
)


def build_rust_cqrs_fixtures(base):
    write(f"{base}/rs_cqrs_good/src/command/place_order_command_service.rs", RS_COMMAND)
    write(f"{base}/rs_cqrs_good/src/query/order_query_service.rs", RS_QUERY)
    bad = f"{base}/rs_cqrs_bad/src"
    write(f"{bad}/query/order_query_service.rs",
          "impl OrderQueryService {\n    pub fn get(&mut self) -> OrderView {\n        self.cache.get()\n    }\n}\n")
    write(f"{bad}/query/stats_query_service.rs",
          "impl StatsQueryService {\n    pub fn hit(&self) {\n        self.seen.insert(1);\n    }\n}\n")
    write(f"{bad}/command/place_order_command_service.rs",
          "fn noise() -> char {\n    let _s = r#\"((\"#;\n    '('\n}\n\n"
          "impl PlaceOrderCommandService {\n    pub async fn place(\n        &self,\n        c: PlaceOrder,\n"
          "    ) -> Result<OrderResponse, PlaceOrderError> {\n        todo!()\n    }\n\n"
          "    pub fn latest(&self) -> Option<OrderSummary> {\n        None\n    }\n\n"
          "    pub(crate) fn view(&self) -> OrderView {\n        todo!()\n    }\n}\n\n"
          "impl PlaceOrderUseCase for PlaceOrderCommandService {\n"
          "    async fn execute(&self, c: PlaceOrder) -> Result<OrderView, PlaceOrderError> {\n        todo!()\n    }\n}\n\n"
          "impl PlaceOrderCommandService {\n    pub fn with_cb<F: Fn()>(&self, f: F) -> OrderSummary {\n        todo!()\n    }\n\n"
          "    pub fn with_arr(&self) -> ([u8; 4], OrderView) {\n        todo!()\n    }\n}\n")


RS_EXPECTED = [
    ("rs-layered-good clean (module roots, tests, target, cfg(test), strings skipped)", "layered", "rs_good", []),
    ("rs-controller-repository paths (grouped, super, crate name, inline, `as`; nested comment and field not)", "layered", "rs_controller_repo", [
        f"L2 controller->repository: src/controller/{n}_controller.rs references the repository module directly"
        for n in ("order", "health", "admin", "status", "alias")]),
    ("rs-flat layers by file name", "layered", "rs_flat", [
        "L1 flat-package: src mixes layers ['controller', 'repository', 'service'] in one folder",
        "L1 flat-package: src/order mixes layers ['controller', 'service'] in one folder",
        "L1 misplaced: src/controller.rs should be under controller/",
        "L1 misplaced: src/service.rs should be under service/",
        "L1 misplaced: src/repository.rs should be under repository/",
        "L1 misplaced: src/order/order_controller.rs should be under controller/",
        "L1 misplaced: src/order/order_service.rs should be under service/"]),
    ("rs-cqrs-good clean (private, nested, and HRTB-impl fns, trait decl, cfg(test), comment skipped)", "cqrs", "rs_cqrs_good", []),
    ("rs-cqrs query &mut self, query insert, command returns read (pub, pub(crate), trait impl, Fn bound, array)", "cqrs", "rs_cqrs_bad", [
        "C1 query-mutation: src/query/order_query_service.rs contains a mutating operation",
        "C1 query-mutation: src/query/stats_query_service.rs contains a mutating operation",
        "C2 command-returns-read: src/command/place_order_command_service.rs::place returns read-shaped "
        "'Result<OrderResponse, PlaceOrderError>'",
        "C2 command-returns-read: src/command/place_order_command_service.rs::latest returns read-shaped "
        "'Option<OrderSummary>'",
        "C2 command-returns-read: src/command/place_order_command_service.rs::view returns read-shaped 'OrderView'",
        "C2 command-returns-read: src/command/place_order_command_service.rs::execute returns read-shaped "
        "'Result<OrderView, PlaceOrderError>'",
        "C2 command-returns-read: src/command/place_order_command_service.rs::with_cb returns read-shaped 'OrderSummary'",
        "C2 command-returns-read: src/command/place_order_command_service.rs::with_arr returns read-shaped "
        "'([u8; 4], OrderView)'"]),
]


CASES = [
    ("layered-good clean", "layered", "good", False),
    ("flat-package violation", "layered", "flat", True),
    ("cqrs-good clean", "cqrs", "cqrs_good", False),
    ("cqrs-bad violation", "cqrs", "cqrs_bad", True),
    ("py-layered-good clean", "layered", "py_good", False),
    ("py-flat violation", "layered", "py_flat", True),
    ("py-cqrs-good clean", "cqrs", "py_good", False),
    ("py-cqrs-bad violation", "cqrs", "py_cqrs_bad", True),
    ("kt-layered-good clean", "layered", "kt_good", False),
    ("kt-flat violation", "layered", "kt_flat", True),
    ("kt-controller-repository violation", "layered", "kt_controller_repo", True),
    ("kt-cqrs-good clean", "cqrs", "kt_cqrs_good", False),
    ("kt-cqrs-query-mutation violation", "cqrs", "kt_cqrs_bad_query", True),
    ("kt-cqrs-command-returns-read violation", "cqrs", "kt_cqrs_bad_command", True),
    ("kt-cqrs-implicit-return violation", "cqrs", "kt_cqrs_implicit", True),
    ("mixed-java-kotlin-good clean", "layered", "mixed_good", False),
    ("mixed-java-kotlin-flat violation", "layered", "mixed_bad", True),
    ("ts-layered-good clean (module, specs, node_modules, dist skipped)", "layered", "ts_good", False),
    ("ts-feature-folder flat violation", "layered", "ts_flat", True),
    ("ts-controller-imports-repository violation", "layered", "ts_controller_repo", True),
    ("ts-cqrs-good clean (spec skipped)", "cqrs", "ts_cqrs_good", False),
    ("ts-cqrs-query-mutation violation", "cqrs", "ts_cqrs_bad_query", True),
    ("ts-cqrs-command-returns-read violation", "cqrs", "ts_cqrs_bad_command", True),
    ("ts-cqrs-implicit-return violation", "cqrs", "ts_cqrs_implicit", True),
    ("ts-cqrs-camelCase name still checked", "cqrs", "ts_cqrs_camel", True),
]


def main():
    print("archlint self-test:")
    with tempfile.TemporaryDirectory() as base:
        for build in (build_fixtures, build_kotlin_layered_fixtures,
                      build_kotlin_cqrs_fixtures, build_mixed_fixtures,
                      build_typescript_layered_fixtures, build_typescript_cqrs_fixtures,
                      build_rust_layered_fixtures, build_rust_violation_fixtures,
                      build_rust_cqrs_fixtures):
            build(base)
        for name, mode, folder, want in CASES:
            expect(name, mode, f"{base}/{folder}", want)
        for name, mode, folder, want in RS_EXPECTED:
            expect_exact(name, mode, f"{base}/{folder}", want)

    print("RESULT:", "PASS" if not FAILURES else f"FAIL ({FAILURES})")
    return 1 if FAILURES else 0


if __name__ == "__main__":
    sys.exit(main())

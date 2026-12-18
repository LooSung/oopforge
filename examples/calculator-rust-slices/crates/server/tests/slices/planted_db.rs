//! Planted cases for the `db` visibility rule beyond the app root, run in the `boundaries`
//! test binary: re-exports from `app` submodules, inline modules, and `lib.rs` are caught;
//! restricted visibilities that stay inside `app`, lifetimes, and parameters are not.

use super::{db_exposures, db_items, db_rule_module};

const SERVICE: &[&str] = &["app", "service"];
const APP: &[&str] = &["app"];

/// Each line is reported where it sits; the app root has its own cases in `boundaries.rs`.
const PLANTED: &[(&[&str], &str)] = &[
    (SERVICE, "pub use super::db::Store;"),
    (SERVICE, "pub(crate) use super::db::{Store as S, self};"),
    (SERVICE, "pub(in crate) use crate::app::db::*;"),
    (SERVICE, "pub mod db;"),
    (SERVICE, "pub(crate) use db::Store;"),
    (SERVICE, "pub type Handle = db::Probe;"),
    (APP, "pub type S = crate::app::db::Store;"),
    (APP, "pub type Rows = Vec<db::Row>;"),
    (APP, "pub type F = fn(&db::Store) -> db::Row;"),
    (APP, "pub use db;"),
    (APP, "pub use self::db as leaked;"),
    (&[], "pub use app::db::Store;"),
    (&[], "pub(crate) use app::db::Store;"),
];

/// Visible only inside `app`, or not a path to `app::db`.
const KEPT: &[(&[&str], &str)] = &[
    (SERVICE, "pub use self::db::Own;"),
    (SERVICE, "pub use store::db::Db;"),
    (SERVICE, "pub type F = fn(db: u8);"),
    (SERVICE, "pub(super) use super::db::Store;"),
    (SERVICE, "pub(in crate::app) use super::db::Store;"),
    (SERVICE, "pub(super) mod db;"),
    (APP, "pub type F = fn(db: u8);"),
    (APP, "pub type R<'db> = &'db str;"),
    (APP, "pub(self) use db::Store;"),
    (APP, "pub(in crate::app) use db::Store;"),
    (APP, "pub use store::db::Db;"),
    (APP, "pub fn f() { pub use db::Store; }"),
    (
        APP,
        "pub const S: &str = \"pub use db::X;\"; /* pub mod db; */",
    ),
];

#[test]
fn catches_db_reexports_in_app_submodules_inline_mods_and_lib() {
    for &(module, line) in PLANTED {
        let source = format!("use x;\n{line}\n");
        assert_eq!(db_items(&source, module), [line], "{line}");
    }
    let inline = "mod inner {\n    pub use super::db::Store;\n}\nmod db;\n";
    assert_eq!(db_exposures(inline), ["pub use super::db::Store;"]);
    let nested = "pub mod a { mod b { pub(crate) use crate::app::db::X; } }";
    assert_eq!(db_exposures(nested), ["pub(crate) use crate::app::db::X;"]);
}

/// Below the app root a path that starts with `db` names `app::db`, as `use super::db;` makes
/// it. A child module of that name in an `app` file is read the same way.
#[test]
fn catches_db_reached_through_an_imported_db_name() {
    let service = "use super::db;\npub use db::Store;\npub type Handle = db::Probe;\n";
    let found = db_items(service, SERVICE);
    assert_eq!(
        found,
        ["pub use db::Store;", "pub type Handle = db::Probe;"]
    );
    let inline = "pub mod extra {\n    use super::db;\n    pub use db::X;\n}\nmod db;\n";
    assert_eq!(db_exposures(inline), ["pub use db::X;"]);
}

#[test]
fn passes_reexports_that_stay_in_app_and_paths_that_are_not_db() {
    for &(module, line) in KEPT {
        assert_eq!(db_items(line, module), Vec::<String>::new(), "{line}");
    }
    let inline = "mod inner {\n    pub(super) use super::db::Store;\n}\n";
    assert_eq!(db_exposures(inline), Vec::<String>::new());
}

#[test]
fn reads_lib_the_app_root_and_app_files_but_not_db() {
    assert_eq!(db_rule_module("lib.rs"), Some(vec![]));
    assert_eq!(db_rule_module("app.rs"), Some(vec!["app"]));
    assert_eq!(db_rule_module("app/mod.rs"), Some(vec!["app"]));
    assert_eq!(
        db_rule_module("app/service.rs"),
        Some(vec!["app", "service"])
    );
    assert_eq!(db_rule_module("app/a/mod.rs"), Some(vec!["app", "a"]));
    for skipped in ["app/db.rs", "app/db/rows.rs", "http/handlers.rs", "main.rs"] {
        assert_eq!(db_rule_module(skipped), None, "{skipped}");
    }
}

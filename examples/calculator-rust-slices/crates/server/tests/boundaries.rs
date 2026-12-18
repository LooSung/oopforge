#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test helpers; a failure here fails the test that called it"
)]

//! The dependency table and the private `app::db` rule on this workspace, with each check
//! also run on a planted violation so a check that never fires is caught.

mod slices;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use slices::{
    Member, Workspace, db_exposures, db_items, db_rule_module, declares_db,
    inherits_workspace_lints, names_sqlx, outside, workspace,
};

const WEB_ALLOWED: &[&str] = &[
    "domain",
    "axum",
    "serde",
    "serde_json",
    "tracing",
    "tower-http",
    "utoipa",
];
const STORE_ALLOWED: &[&str] = &["sqlx"];

#[test]
fn domain_has_no_dependencies() {
    let this = this_workspace();
    for domain in this.in_role(&this.domain) {
        assert_eq!(
            outside(domain, &[]),
            Vec::<String>::new(),
            "{}",
            domain.name
        );
    }
}

#[test]
fn shared_crates_keep_to_their_lists() {
    let this = this_workspace();

    assert_eq!(
        outside(this.named("web"), WEB_ALLOWED),
        Vec::<String>::new()
    );
    assert_eq!(
        outside(this.named("store"), STORE_ALLOWED),
        Vec::<String>::new()
    );
}

#[test]
fn features_never_depend_on_each_other() {
    let this = this_workspace();

    let listings = this.feature_listings(|member| this.features.contains(&member.dir));

    assert_eq!(listings, Vec::<String>::new());
}

#[test]
fn only_server_depends_on_features() {
    let this = this_workspace();

    let listings = this.feature_listings(|member| !this.composition.contains(&member.dir));

    assert_eq!(listings, Vec::<String>::new());
    assert_eq!(this.composition, ["crates/server"]);
}

#[test]
fn db_is_a_private_module_of_app() {
    let this = this_workspace();
    for feature in this.in_role(&this.features) {
        let src = Path::new(&this.root).join(&feature.dir).join("src");
        let app_root = fs::read_to_string(app_root_file(&src)).unwrap();
        let crate_root = fs::read_to_string(src.join("lib.rs")).unwrap();
        let name = &feature.name;
        assert!(app_root.lines().any(|l| l.trim() == "mod db;"), "{name}");
        assert_eq!(db_exposures(&app_root), Vec::<String>::new(), "{name}");
        assert_eq!(db_items_under(&src), Vec::<String>::new(), "{name}");
        assert!(!declares_db(&crate_root), "{name}");
        assert!(!src.join("db.rs").exists() && !src.join("db").exists());
    }
}

#[test]
fn sqlx_appears_only_in_app_db_of_a_feature() {
    let this = this_workspace();
    let mut naming = Vec::new();
    for member in this.members.iter().filter(|member| member.name != "store") {
        let src = Path::new(&this.root).join(&member.dir).join("src");
        let db = src.join("app").join("db");
        let outside_db = rust_files(&src).into_iter().filter(|file| {
            !(this.features.contains(&member.dir) && file.with_extension("").starts_with(&db))
        });
        let read = |file: &PathBuf| names_sqlx(&fs::read_to_string(file).unwrap());
        naming.extend(outside_db.filter(read));
    }
    assert_eq!(
        naming,
        Vec::<PathBuf>::new(),
        "store owns the pool; features own SQL"
    );
}

#[test]
fn every_member_inherits_the_workspace_lints() {
    let this = this_workspace();
    for member in &this.members {
        let manifest = Path::new(&this.root).join(&member.dir).join("Cargo.toml");
        let text = fs::read_to_string(manifest).unwrap();
        assert!(inherits_workspace_lints(&text), "{}", member.name);
    }
}

const PLANTED: &str = r#"{
  "workspace_root": "/w",
  "metadata": {"domainforge": {"domain": ["crates/domain"],
    "features": ["crates/a", "crates/b"], "composition": ["crates/server"]}},
  "packages": [
    {"name": "domain", "manifest_path": "/w/crates/domain/Cargo.toml",
     "dependencies": [{"name": "serde"}]},
    {"name": "a", "manifest_path": "/w/crates/a/Cargo.toml",
     "dependencies": [{"name": "b", "rename": "renamed_b"}, {"name": "domain"}]},
    {"name": "b", "manifest_path": "/w/crates/b/Cargo.toml", "dependencies": []},
    {"name": "web", "manifest_path": "/w/crates/web/Cargo.toml",
     "dependencies": [{"name": "a"}]},
    {"name": "server", "manifest_path": "/w/crates/server/Cargo.toml",
     "dependencies": [{"name": "a"}, {"name": "b"}]}
  ]
}"#;

#[test]
fn catches_planted_dependency_violations() {
    let planted = workspace(PLANTED);

    let between = planted.feature_listings(|member| planted.features.contains(&member.dir));
    let not_composed = planted.feature_listings(|m| !planted.composition.contains(&m.dir));

    assert_eq!(between, ["a lists b"]);
    assert_eq!(not_composed, ["a lists b", "web lists a"]);
    assert_eq!(outside(planted.named("domain"), &[]), ["serde"]);
}

const PLANTED_SPELLINGS: &str = r#"{
  "workspace_root": "/w",
  "metadata": {"domainforge": {"domain": ["./crates/domain/"],
    "features": ["crates/./a", "crates/missing"], "composition": ["crates/server"]}},
  "packages": [
    {"name": "domain", "manifest_path": "/w/crates/domain/Cargo.toml",
     "dependencies": [{"name": "serde"}]},
    {"name": "a", "manifest_path": "/w/crates/a/Cargo.toml", "dependencies": []},
    {"name": "server", "manifest_path": "/w/crates/server/Cargo.toml",
     "dependencies": [{"name": "a"}]}
  ]
}"#;

#[test]
fn matches_role_paths_by_component_and_reports_one_that_names_no_member() {
    let planted = workspace(PLANTED_SPELLINGS);

    let domain: Vec<&Member> = planted.in_role(&planted.domain).collect();
    let features: Vec<&str> = planted
        .in_role(&planted.features)
        .map(|m| m.name.as_str())
        .collect();

    assert_eq!(domain.len(), 1);
    assert_eq!(outside(domain[0], &[]), ["serde"]);
    assert_eq!(features, ["a"]);
    assert_eq!(planted.unmatched_roles(), ["crates/missing"]);
}

#[test]
fn every_role_path_names_one_member() {
    let this = this_workspace();

    assert_eq!(this.unmatched_roles(), Vec::<String>::new());
}

#[test]
fn catches_a_db_module_that_is_not_private() {
    let exposed = [
        "pub mod db;",
        "pub(crate) mod db;",
        "pub(in crate::app) mod db;",
        "pub use db::Store;",
        "pub(crate) use self::db::{insert, find};",
    ];
    for line in exposed {
        assert_eq!(db_exposures(&format!("mod x;\n{line}\n")), [line], "{line}");
    }
    let private = "mod db;\npub use crate::CalculationService;\nuse db::Store;\n// pub mod db;";
    assert_eq!(db_exposures(private), Vec::<String>::new());
}

#[test]
fn catches_a_db_module_outside_app() {
    assert!(declares_db("mod app;\nmod db;\npub mod http;\n"));
    assert!(declares_db("pub(crate) mod db;\n"));
    assert!(!declares_db("mod app;\npub mod http;\n// mod db;\n"));
}

#[test]
fn catches_sqlx_named_outside_app_db() {
    assert!(names_sqlx("use axum::Json;\nuse sqlx::Row;\n"));
    assert!(names_sqlx("let pool: &sqlx::SqlitePool = db.pool();"));
    assert!(!names_sqlx("use store::Db;\n// sqlx stays in app::db\n"));
}

#[test]
fn recognizes_both_spellings_of_the_lints_inheritance() {
    assert!(inherits_workspace_lints("[lints]\nworkspace = true\n"));
    assert!(inherits_workspace_lints("[lints]\r\nworkspace=true\r\n"));
    assert!(inherits_workspace_lints("lints.workspace = true\n"));
    assert!(!inherits_workspace_lints("[lints]\nworkspace = false\n"));
    assert!(!inherits_workspace_lints("[features]\nworkspace = true\n"));
}

/// Every check on this workspace starts here, so a role path that names no member fails
/// them all instead of letting them loop over nothing.
fn this_workspace() -> Workspace {
    let this = workspace(&cargo_metadata());
    let unmatched = this.unmatched_roles();
    assert!(
        unmatched.is_empty(),
        "role paths with no member: {unmatched:?}"
    );
    this
}

fn cargo_metadata() -> String {
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo metadata runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    String::from_utf8(output.stdout).unwrap()
}

/// `src/app.rs`, or `src/app/mod.rs` in the older layout.
fn app_root_file(src: &Path) -> PathBuf {
    let file = src.join("app.rs");
    if file.exists() {
        file
    } else {
        src.join("app").join("mod.rs")
    }
}

/// `db_items` over `lib.rs` and every file under `app/` but `app/db.rs` and `app/db/`.
fn db_items_under(src: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for file in rust_files(src) {
        let relative = file
            .strip_prefix(src)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if let Some(module) = db_rule_module(&relative) {
            let source = fs::read_to_string(&file).unwrap();
            let items = db_items(&source, &module).into_iter();
            found.extend(items.map(|item| format!("{relative}: {item}")));
        }
    }
    found
}

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path());
    entries
        .flat_map(|path| match path.is_dir() {
            true => rust_files(&path),
            false => Vec::from_iter(path.extension().is_some_and(|e| e == "rs").then_some(path)),
        })
        .collect()
}

//! The layer rules as a source scan: modules of one crate are invisible to `cargo metadata`,
//! and the compiler allows any `crate::` path between them.

use std::fs;
use std::path::{Path, PathBuf};

const FORBIDDEN_LAYERS: &[(&str, &[&str])] = &[
    ("controller", &["repository"]),
    ("service", &["controller"]),
    ("repository", &["controller", "service"]),
    ("domain", &["controller", "service", "repository"]),
];
const FRAMEWORKS: &[&str] = &[
    "axum",
    "serde",
    "serde_json",
    "tokio",
    "tower",
    "tower_http",
    "tracing",
    "utoipa",
    "utoipa_axum",
];

#[test]
fn layers_only_depend_downward() {
    for (layer, forbidden) in FORBIDDEN_LAYERS {
        assert_never_names(layer, forbidden);
    }
}

#[test]
fn domain_is_framework_free() {
    assert_never_names("domain", FRAMEWORKS);
}

#[test]
fn the_scan_catches_paths_and_grouped_imports() {
    let naming = [
        "use crate::repository::CalculationRepository;",
        "use crate::{domain::Operator, repository};",
        "pub use super::super::repository as store;",
        "let store = crate::repository::InMemoryCalculationRepository::default();",
    ];
    let innocent = [
        "use super::calculation_repository::CalculationRepository;",
        "let repository = 1; // crate::repository",
    ];

    assert!(naming.iter().all(|code| names(code, "repository")));
    assert!(!innocent.iter().any(|code| names(code, "repository")));
}

fn assert_never_names(layer: &str, forbidden: &[&str]) {
    for file in layer_files(layer) {
        let source = fs::read_to_string(&file).unwrap();
        for name in forbidden {
            assert!(!names(&source, name), "{} names {name}", file.display());
        }
    }
}

/// `src/<layer>.rs` and every file under `src/<layer>/`. Fails if the folder is missing, so a
/// rule can never pass on nothing.
fn layer_files(layer: &str) -> Vec<PathBuf> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![source.join(format!("{layer}.rs"))];
    collect(&source.join(layer), &mut files);
    assert!(files.len() > 1, "src/{layer}/ holds no file");
    files
}

fn collect(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, files);
        } else {
            files.push(path);
        }
    }
}

/// True when `name` is a path segment or part of a `use` statement, comments aside.
fn names(source: &str, name: &str) -> bool {
    let code: Vec<&str> = source
        .lines()
        .map(|line| line.split("//").next().unwrap_or_default())
        .collect();
    code.join("\n").split(';').any(|statement| {
        let imports = statement.split_whitespace().any(|word| word == "use");
        statement.match_indices(name).any(|(start, _)| {
            let (before, after) = (&statement[..start], &statement[start + name.len()..]);
            let whole = !before.ends_with(is_identifier) && !after.starts_with(is_identifier);
            whole && (imports || before.ends_with("::") || after.starts_with("::"))
        })
    })
}

fn is_identifier(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

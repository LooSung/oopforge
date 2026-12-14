#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

const DOMAIN_ALLOWED: &[&str] = &["thiserror", "uuid"];
const APPLICATION_ALLOWED: &[&str] = &["domain", "thiserror", "uuid"];

#[test]
fn domain_depends_on_thiserror_and_uuid_only() {
    assert_within("domain", DOMAIN_ALLOWED);
}

#[test]
fn application_depends_on_the_domain_only() {
    assert_within("application", APPLICATION_ALLOWED);
}

#[test]
fn command_and_query_sides_are_isolated() {
    assert_never_names("command", "query");
    assert_never_names("query", "command");
}

#[test]
fn only_the_app_depends_on_adapters() {
    for package in packages() {
        let name = package["name"].as_str().unwrap();
        if name != "app" {
            assert!(
                !dependencies(&package).contains(&"adapters".to_owned()),
                "{name} depends on adapters"
            );
        }
    }
}

#[test]
fn every_member_inherits_the_workspace_lints() {
    for package in packages() {
        let manifest = fs::read_to_string(package["manifest_path"].as_str().unwrap()).unwrap();
        assert!(inherits_workspace_lints(&manifest), "{}", package["name"]);
    }
}

#[test]
fn recognizes_both_spellings_of_the_lints_inheritance() {
    assert!(inherits_workspace_lints("[lints]\nworkspace = true\n"));
    assert!(inherits_workspace_lints("[lints]\r\nworkspace=true\r\n"));
    assert!(inherits_workspace_lints(
        "[lints]\n\n# shared\nworkspace = true\n"
    ));
    assert!(inherits_workspace_lints("lints.workspace = true\n"));
    assert!(!inherits_workspace_lints("[lints]\nworkspace = false\n"));
    assert!(!inherits_workspace_lints("[features]\nworkspace = true\n"));
}

fn inherits_workspace_lints(manifest: &str) -> bool {
    let lines: Vec<String> = manifest
        .lines()
        .map(|line| line.split_whitespace().collect::<String>())
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    lines.iter().any(|line| line == "lints.workspace=true")
        || lines
            .windows(2)
            .any(|pair| pair[0] == "[lints]" && pair[1] == "workspace=true")
}

/// One crate holds both sides, so the compiler cannot keep them apart.
fn assert_never_names(side: &str, other: &str) {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("../application/src");
    let mut files = rust_files(&sources.join(side));
    files.push(sources.join(format!("{side}.rs")));
    for file in files {
        let code = fs::read_to_string(&file).unwrap();
        assert!(!names(&code, other), "{} names `{other}`", file.display());
    }
}

fn rust_files(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(rust_files(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    files
}

/// Comment lines are prose; anywhere else the module name as a whole word is a path into it.
fn names(code: &str, module: &str) -> bool {
    code.lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| line.split(|c: char| !c.is_alphanumeric() && c != '_'))
        .any(|word| word == module)
}

fn assert_within(name: &str, allowed: &[&str]) {
    let package = packages()
        .into_iter()
        .find(|package| package["name"] == name)
        .unwrap();
    let outside: Vec<String> = dependencies(&package)
        .into_iter()
        .filter(|dependency| !allowed.contains(&dependency.as_str()))
        .collect();
    assert!(
        outside.is_empty(),
        "{name} depends on {outside:?}; allowed: {allowed:?}"
    );
}

fn dependencies(package: &Value) -> Vec<String> {
    let listed = package["dependencies"].as_array().unwrap();
    listed
        .iter()
        .map(|dependency| dependency["name"].as_str().unwrap().to_owned())
        .collect()
}

fn packages() -> Vec<Value> {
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
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: Value = serde_json::from_slice(&output.stdout).unwrap();
    metadata["packages"].as_array().unwrap().clone()
}

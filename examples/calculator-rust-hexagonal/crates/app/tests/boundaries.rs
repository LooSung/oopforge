#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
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

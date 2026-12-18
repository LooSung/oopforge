#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a check that cannot read its input fails the test that called it"
)]

//! The slices rules as pure functions of text, so `boundaries.rs` runs each one on this
//! workspace and on a planted violation. Roles come from `[workspace.metadata.domainforge]`,
//! the table `scripts/ci/archlint.py slices` reads too.

use std::path::{Component, Path};

use serde_json::Value;

pub struct Member {
    pub name: String,
    pub dir: String,
    pub dependencies: Vec<String>,
}

pub struct Workspace {
    pub root: String,
    pub members: Vec<Member>,
    pub domain: Vec<String>,
    pub features: Vec<String>,
    pub composition: Vec<String>,
}

/// Reads `cargo metadata --format-version 1 --no-deps` output. A dependency is named by its
/// package, so a renamed dependency still counts; dev and build dependencies count too.
pub fn workspace(metadata: &str) -> Workspace {
    let metadata: Value = serde_json::from_str(metadata).expect("cargo metadata JSON");
    let root = metadata["workspace_root"].as_str().unwrap().to_owned();
    let table = &metadata["metadata"]["domainforge"];
    let packages = metadata["packages"].as_array().unwrap();
    Workspace {
        members: packages
            .iter()
            .map(|package| member(package, &root))
            .collect(),
        domain: role(table, "domain"),
        features: role(table, "features"),
        composition: role(table, "composition"),
        root,
    }
}

fn member(package: &Value, root: &str) -> Member {
    let manifest = Path::new(package["manifest_path"].as_str().unwrap());
    let dir = manifest.parent().unwrap().strip_prefix(root).unwrap();
    let parts: Vec<String> = dir
        .iter()
        .map(|part| part.to_string_lossy().into())
        .collect();
    let listed = package["dependencies"].as_array().unwrap();
    Member {
        name: package["name"].as_str().unwrap().to_owned(),
        dir: parts.join("/"),
        dependencies: listed
            .iter()
            .map(|d| d["name"].as_str().unwrap().into())
            .collect(),
    }
}

fn role(table: &Value, key: &str) -> Vec<String> {
    let listed = table[key]
        .as_array()
        .expect("a role list in the metadata table");
    listed
        .iter()
        .map(|dir| normalized(dir.as_str().unwrap()))
        .collect()
}

/// `./crates/domain/` and `crates/domain` name the same member, as they do for cargo.
pub fn normalized(dir: &str) -> String {
    let parts = Path::new(dir).components();
    let named = parts.filter(|part| !matches!(part, Component::CurDir));
    let names: Vec<String> = named
        .map(|part| part.as_os_str().to_string_lossy().into())
        .collect();
    names.join("/")
}

impl Workspace {
    pub fn named(&self, name: &str) -> &Member {
        self.members.iter().find(|m| m.name == name).unwrap()
    }

    pub fn in_role<'a>(&'a self, dirs: &'a [String]) -> impl Iterator<Item = &'a Member> {
        self.members
            .iter()
            .filter(|member| dirs.contains(&member.dir))
    }

    /// Role paths that do not name exactly one member. Such a path would leave every check of
    /// its role looping over nothing, and passing.
    pub fn unmatched_roles(&self) -> Vec<String> {
        let listed = self
            .domain
            .iter()
            .chain(&self.features)
            .chain(&self.composition);
        let matches = |dir: &String| self.members.iter().filter(|m| &m.dir == dir).count();
        listed.filter(|dir| matches(dir) != 1).cloned().collect()
    }

    /// `"<member> lists <feature>"` for each member that `chosen` selects.
    pub fn feature_listings(&self, chosen: impl Fn(&Member) -> bool) -> Vec<String> {
        let features: Vec<&str> = self
            .in_role(&self.features)
            .map(|m| m.name.as_str())
            .collect();
        let listers = self.members.iter().filter(|member| chosen(member));
        let listings = listers.flat_map(|member| {
            let named = member
                .dependencies
                .iter()
                .filter(|d| features.contains(&d.as_str()));
            named.map(move |feature| format!("{} lists {feature}", member.name))
        });
        listings.collect()
    }
}

pub fn outside(member: &Member, allowed: &[&str]) -> Vec<String> {
    let listed = member.dependencies.iter();
    listed
        .filter(|d| !allowed.contains(&d.as_str()))
        .cloned()
        .collect()
}

/// Lines of an `app` root that make `db` visible: `pub mod db;`, `pub(crate) mod db;`, or a
/// `pub use` of anything under `db`.
pub fn db_exposures(app_root: &str) -> Vec<String> {
    let code = app_root.lines().map(code_of);
    code.filter(|line| exposes_db(line))
        .map(str::to_owned)
        .collect()
}

fn exposes_db(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("pub") else {
        return false;
    };
    if !rest.starts_with(|c: char| c.is_whitespace() || c == '(') {
        return false;
    }
    let words: Vec<&str> = identifiers(after_restriction(rest)).collect();
    match words.as_slice() {
        ["mod", "db", ..] => true,
        ["use", path @ ..] => path.contains(&"db"),
        _ => false,
    }
}

fn after_restriction(rest: &str) -> &str {
    match rest.trim_start().strip_prefix('(') {
        Some(inside) => inside.split_once(')').map_or("", |(_, after)| after),
        None => rest,
    }
}

/// True when a crate root declares `mod db` at any visibility: `db` belongs inside `app`.
pub fn declares_db(crate_root: &str) -> bool {
    let code = crate_root.lines().map(code_of);
    code.map(|line| identifiers(line).collect::<Vec<_>>())
        .any(|words| {
            let start = words.iter().position(|word| *word == "mod");
            start.is_some_and(|at| words.get(at + 1) == Some(&"db"))
        })
}

pub fn names_sqlx(source: &str) -> bool {
    let code = source.lines().map(code_of);
    code.flat_map(identifiers).any(|word| word == "sqlx")
}

pub fn inherits_workspace_lints(manifest: &str) -> bool {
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

fn code_of(line: &str) -> &str {
    line.split("//").next().unwrap_or_default().trim()
}

fn identifiers(line: &str) -> impl Iterator<Item = &str> {
    let words = line.split(|c: char| !(c.is_alphanumeric() || c == '_'));
    words.filter(|word| !word.is_empty())
}

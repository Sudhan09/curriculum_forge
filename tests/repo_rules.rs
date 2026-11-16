//! Repository rules the compiler can't enforce, checked over the whole workspace.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::path::Path;
use std::process::Command;

use serde_json::Value;

/// The product crates; testkit may use every one of them.
const PRODUCT: &[&str] = &[
    "files",
    "course",
    "recording",
    "package",
    "checks",
    "page",
    "agents",
    "runs",
    "engine",
    "forge",
];

/// Each workspace crate and the project crates its normal dependencies may name (low-level design 3).
const ALLOWED: &[(&str, &[&str])] = &[
    ("files", &[]),
    ("course", &["files"]),
    ("recording", &[]),
    ("package", &["course", "files"]),
    ("checks", &["package", "course", "recording"]),
    ("page", &["package", "course", "recording"]),
    ("agents", &["package", "course", "files"]),
    ("runs", &["recording", "course", "package", "files"]),
    (
        "engine",
        &[
            "package",
            "course",
            "recording",
            "checks",
            "page",
            "agents",
            "runs",
            "files",
        ],
    ),
    (
        "forge",
        &["engine", "package", "course", "agents", "runs", "files"],
    ),
    (
        "forge-tools",
        &["course", "checks", "agents", "recording", "files"],
    ),
    ("testkit", PRODUCT),
    ("repo-tests", &[]),
];

/// One dependency line of a workspace crate, as cargo metadata reports it.
struct Dependency {
    user: String,
    used: String,
    kind: String,
}

/// The workspace crates' names and every dependency they declare on another workspace crate.
fn workspace() -> (Vec<String>, Vec<Dependency>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(root)
        .output()
        .expect("cargo metadata starts");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: Value =
        serde_json::from_slice(&output.stdout).expect("cargo metadata prints JSON");
    let packages = metadata["packages"]
        .as_array()
        .expect("cargo metadata lists packages");
    let names: Vec<String> = packages
        .iter()
        .map(|p| p["name"].as_str().unwrap_or_default().to_owned())
        .collect();
    let mut dependencies = Vec::new();
    for package in packages {
        for dependency in package["dependencies"].as_array().into_iter().flatten() {
            let used = dependency["name"].as_str().unwrap_or_default();
            if names.iter().any(|n| n == used) {
                dependencies.push(Dependency {
                    user: package["name"].as_str().unwrap_or_default().to_owned(),
                    used: used.to_owned(),
                    kind: dependency["kind"].as_str().unwrap_or("normal").to_owned(),
                });
            }
        }
    }
    (names, dependencies)
}

#[test]
fn every_crate_uses_only_its_allowed_crates() {
    let (names, dependencies) = workspace();
    let mut broken = Vec::new();
    for (module, _) in ALLOWED {
        if !names.iter().any(|n| n == module) {
            broken.push(format!(
                "{module} has a row in ALLOWED but no crate in the workspace"
            ));
        }
    }
    for name in &names {
        if !ALLOWED.iter().any(|(module, _)| module == name) {
            broken.push(format!(
                "{name} is in the workspace but has no row in ALLOWED"
            ));
        }
    }
    for d in dependencies.iter().filter(|d| d.kind != "dev") {
        let allowed = ALLOWED
            .iter()
            .find(|(module, _)| *module == d.user)
            .map_or(&[][..], |(_, a)| *a);
        if !allowed.contains(&d.used.as_str()) {
            broken.push(format!(
                "{} uses {} as a {} dependency, which low-level design 3 forbids",
                d.user, d.used, d.kind
            ));
        }
    }
    assert!(
        broken.is_empty(),
        "module boundaries broken:\n{}",
        broken.join("\n")
    );
}

#[test]
fn testkit_is_only_a_dev_dependency() {
    let (_, dependencies) = workspace();
    let broken: Vec<String> = dependencies
        .iter()
        .filter(|d| d.used == "testkit" && d.kind != "dev")
        .map(|d| format!("{} lists testkit as a {} dependency", d.user, d.kind))
        .collect();
    assert!(
        broken.is_empty(),
        "testkit must be a dev-dependency only:\n{}",
        broken.join("\n")
    );
}

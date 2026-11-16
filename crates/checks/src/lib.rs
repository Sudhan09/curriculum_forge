//! Runs every exact check as a pure function, each with its mode (judging or shadow).

mod lines;

use std::collections::BTreeMap;
use std::panic::{self, AssertUnwindSafe};

use course::Course;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Whether a check's findings block delivery (judging) or are only recorded (shadow).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Judging,
    Shadow,
}

/// One problem a check found, with where it is and how to fix it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckFinding {
    pub document: String,
    pub what: String,
    pub fix: String,
}

/// One check's result, tied to the exact files, check code and rule data it judged.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckReport {
    pub schema: u32,
    pub check: String,
    pub implementation_hash: String,
    pub rule_data_hash: String,
    pub mode: Mode,
    pub judged: BTreeMap<String, String>,
    pub passed: bool,
    pub findings: Vec<CheckFinding>,
}

/// What every check reads: the course's rules and the package's committed files with their hashes.
#[derive(Clone, Debug)]
pub struct CheckInputs {
    pub line_targets: BTreeMap<String, u32>,
    pub files: BTreeMap<String, Vec<u8>>,
    pub hashes: BTreeMap<String, String>,
}

impl CheckInputs {
    /// Takes the course's rules and the package's committed files, by their path inside the package.
    pub fn new(course: &Course, files: BTreeMap<String, Vec<u8>>) -> CheckInputs {
        let targets = &course.settings().line_targets;
        let line_targets = BTreeMap::from([
            ("theory".to_string(), targets.theory),
            ("practical".to_string(), targets.practical),
            ("answers".to_string(), targets.answers),
        ]);
        let hashes = files
            .iter()
            .map(|(path, bytes)| (path.clone(), hash(bytes)))
            .collect();
        CheckInputs {
            line_targets,
            files,
            hashes,
        }
    }

    /// A draft document's text by kind, if the package has it.
    pub fn document(&self, kind: &str) -> Option<String> {
        self.files
            .get(&format!("drafts/{kind}.md"))
            .map(|b| String::from_utf8_lossy(b).into_owned())
    }
}

pub(crate) fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// One exact check: its name, its source text (hashed as its implementation) and the rule it applies.
pub(crate) struct Check {
    pub name: &'static str,
    pub source: &'static str,
    pub rule_data: fn(&CheckInputs) -> String,
    pub run: fn(&CheckInputs) -> Vec<CheckFinding>,
}

const CHECKS: &[Check] = &[lines::CHECK];

fn report(check: &Check, inputs: &CheckInputs, findings: Vec<CheckFinding>) -> CheckReport {
    CheckReport {
        schema: 1,
        check: check.name.to_string(),
        implementation_hash: hash(check.source.as_bytes()),
        rule_data_hash: hash((check.rule_data)(inputs).as_bytes()),
        mode: Mode::Shadow,
        judged: inputs.hashes.clone(),
        passed: findings.is_empty(),
        findings,
    }
}

/// Runs one check; a check that panics becomes a failed report instead of stopping the others.
pub(crate) fn run_one(check: &Check, inputs: &CheckInputs) -> CheckReport {
    match panic::catch_unwind(AssertUnwindSafe(|| (check.run)(inputs))) {
        Ok(findings) => report(check, inputs, findings),
        Err(_) => report(
            check,
            inputs,
            vec![CheckFinding {
                document: String::new(),
                what: format!("the {} check crashed", check.name),
                fix: "nothing in the package; the check itself is logged for the owner".to_string(),
            }],
        ),
    }
}

/// Each check's current version: the hashes of its code and of the rule data the course gives it.
pub fn versions(course: &Course) -> BTreeMap<String, (String, String)> {
    let inputs = CheckInputs::new(course, BTreeMap::new());
    CHECKS
        .iter()
        .map(|check| {
            let rule = hash((check.rule_data)(&inputs).as_bytes());
            (
                check.name.to_string(),
                (hash(check.source.as_bytes()), rule),
            )
        })
        .collect()
}

/// Runs every check over the package's files and returns one report per check.
pub fn run_all(inputs: &CheckInputs) -> Vec<CheckReport> {
    CHECKS.iter().map(|check| run_one(check, inputs)).collect()
}

/// Runs a check function as the named check, so tests can plant a crashing one.
pub fn run_as(
    name: &'static str,
    run: fn(&CheckInputs) -> Vec<CheckFinding>,
    inputs: &CheckInputs,
) -> CheckReport {
    run_one(
        &Check {
            name,
            source: "",
            rule_data: |_| String::new(),
            run,
        },
        inputs,
    )
}

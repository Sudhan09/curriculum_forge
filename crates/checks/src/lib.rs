//! Runs every exact check as a pure function, each with its mode (judging or shadow).

mod accepted;
mod answers;
mod banned;
mod coverage;
mod flow;
mod inputs;
mod leaks;
mod lines;
mod links;
mod prose;
mod replay;
mod shape;
mod taught;
mod words;

/// A Theory or Practical document's lines for one study day, and for one weekend day (goals 1 to 4).
pub const STUDY_LINES: u32 = 500;
/// See STUDY_LINES.
pub const WEEKEND_LINES: u32 = 350;

use std::collections::BTreeMap;
use std::panic::{self, AssertUnwindSafe};
use std::time::{Duration, Instant};

use course::{Course, PackageId};
use serde::{Deserialize, Serialize};

pub use inputs::CheckInputs;
pub(crate) use inputs::hash;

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
    /// The concept or part heading it is in, never a line number, so its condition keeps one id.
    #[serde(default)]
    pub section: String,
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

/// One exact check: its name, its source text (hashed as its implementation) and the rule it applies.
pub(crate) struct Check {
    pub name: &'static str,
    /// The rule in words, for the Reviewer's brief while the check is in shadow mode.
    pub rule: &'static str,
    pub source: &'static str,
    pub rule_data: fn(&CheckInputs) -> String,
    pub run: fn(&CheckInputs) -> Vec<CheckFinding>,
}

/// The readers every check runs on, so a change to them is a change to every check.
const SHARED: [&str; 2] = [include_str!("prose.rs"), include_str!("inputs.rs")];

/// A check's implementation hash: its own file and the shared readers.
fn implementation_hash(check: &Check) -> String {
    let mut text = check.source.to_string();
    for shared in SHARED {
        text.push_str(shared);
    }
    hash(text.as_bytes())
}

const CHECKS: &[Check] = &[
    accepted::CHECK,
    answers::CHECK,
    banned::CHECK,
    coverage::CHECK,
    flow::CHECK,
    leaks::CHECK,
    links::CHECK,
    lines::CHECK,
    replay::CHECK,
    shape::CHECK,
    taught::CHECK,
    words::CHECK,
];

fn report(check: &Check, inputs: &CheckInputs, findings: Vec<CheckFinding>) -> CheckReport {
    CheckReport {
        schema: 1,
        check: check.name.to_string(),
        implementation_hash: implementation_hash(check),
        rule_data_hash: hash((check.rule_data)(inputs).as_bytes()),
        mode: mode_of(check),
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
                section: String::new(),
                what: format!("the {} check crashed", check.name),
                fix: "nothing in the package; the check itself is logged for the owner".to_string(),
            }],
        ),
    }
}

/// Each check's current version: the hashes of its code and of the rule data the course gives it for the package, and its mode.
pub fn versions(
    course: &Course,
    id: Option<&PackageId>,
) -> BTreeMap<String, (String, String, Mode)> {
    let inputs = match id {
        Some(id) => CheckInputs::for_package(course, id, BTreeMap::new()),
        None => CheckInputs::new(course, BTreeMap::new()),
    };
    CHECKS
        .iter()
        .map(|check| {
            let rule = hash((check.rule_data)(&inputs).as_bytes());
            (
                check.name.to_string(),
                (implementation_hash(check), rule, mode_of(check)),
            )
        })
        .collect()
}

/// Runs one named check alone, timing only its judgement: whether it found the rule broken, and how long it took.
pub fn run_timed(name: &str, inputs: &CheckInputs) -> Option<(bool, Duration)> {
    let check = CHECKS.iter().find(|c| c.name == name)?;
    let started = Instant::now();
    let findings = panic::catch_unwind(AssertUnwindSafe(|| (check.run)(inputs)));
    let took = started.elapsed();
    Some((findings.map_or(true, |f| !f.is_empty()), took))
}

/// Every check's name and rule in words, as a judge reads them.
pub fn rules() -> Vec<(&'static str, &'static str)> {
    CHECKS.iter().map(|c| (c.name, c.rule)).collect()
}

/// What the checks read for a package besides its files, for a judge that judges their rules: line targets, week
/// plan, terms later weeks teach, tone lint, calendars and earlier documents' headings.
pub fn context(inputs: &CheckInputs) -> serde_json::Value {
    serde_json::json!({
        "line_targets": inputs.line_targets,
        "week_plan": inputs.plan,
        "proof_course": inputs.proof,
        "terms_later_weeks_teach": inputs.later_terms,
        "tone_lint": inputs.tone_lint,
        "calendars": inputs.calendars,
        "earlier_documents_headings": inputs.earlier,
    })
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
            rule: "",
            source: "",
            rule_data: |_| String::new(),
            run,
        },
        inputs,
    )
}

/// One check's A/B result against Sol on hand-marked texts, as forge-tools calibrate writes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckRecord {
    pub check: String,
    pub mode: Mode,
    /// The check's implementation hash when it was calibrated; empty before its first calibration.
    pub implementation_hash: String,
    pub texts: u32,
    pub check_right: u32,
    pub sol_right: u32,
    pub check_ms: u64,
    pub sol_ms: u64,
    pub sol_model: String,
    pub sol_effort: String,
    pub date: String,
    pub evidence_hash: String,
}

/// The least hand-marked texts a calibration needs (goal 32).
pub const LEAST_TEXTS: u32 = 10;

/// The model judge every check must beat, and the effort it judges at (goal 32).
pub const SOL_MODEL: &str = "gpt-6.1-sol";
/// See SOL_MODEL.
pub const SOL_EFFORT: &str = "xhigh";

impl CheckRecord {
    /// Whether this record lets its check judge: at least 10 texts, right more often than Sol, faster, on this code.
    pub fn beats_sol(&self, implementation_hash: &str) -> bool {
        self.mode == Mode::Judging
            && self.sol_model == SOL_MODEL
            && self.sol_effort == SOL_EFFORT
            && self.texts >= LEAST_TEXTS
            && self.check_right > self.sol_right
            && self.check_ms < self.sol_ms
            && self.implementation_hash == implementation_hash
    }

    /// The record of a check never calibrated: shadow, with no numbers.
    fn uncalibrated(check: &str) -> CheckRecord {
        CheckRecord {
            check: check.to_string(),
            mode: Mode::Shadow,
            implementation_hash: String::new(),
            texts: 0,
            check_right: 0,
            sol_right: 0,
            check_ms: 0,
            sol_ms: 0,
            sol_model: String::new(),
            sol_effort: String::new(),
            date: String::new(),
            evidence_hash: String::new(),
        }
    }
}

/// crates/checks/modes.json, embedded when forge is built.
const MODES: &str = include_str!("../modes.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModesFile {
    schema: u32,
    records: Vec<CheckRecord>,
}

/// Every record in modes.json as written, including any for a check that no longer exists.
pub fn records() -> Vec<CheckRecord> {
    serde_json::from_str::<ModesFile>(MODES)
        .ok()
        .filter(|file| file.schema == 1)
        .map(|file| file.records)
        .unwrap_or_default()
}

/// Each check's record; a check without one in modes.json is shadow.
pub fn list() -> Vec<CheckRecord> {
    let written = records();
    CHECKS
        .iter()
        .map(|check| {
            written
                .iter()
                .find(|r| r.check == check.name)
                .cloned()
                .unwrap_or_else(|| CheckRecord::uncalibrated(check.name))
        })
        .collect()
}

/// Each check's current implementation hash, by name.
pub fn implementation_hashes() -> BTreeMap<String, String> {
    CHECKS
        .iter()
        .map(|check| (check.name.to_string(), implementation_hash(check)))
        .collect()
}

/// A check judges only while its record beats Sol on its current code; otherwise it is shadow.
fn mode_of(check: &Check) -> Mode {
    let current = implementation_hash(check);
    let judging = records()
        .iter()
        .any(|r| r.check == check.name && r.beats_sol(&current));
    if judging { Mode::Judging } else { Mode::Shadow }
}

/// A rule a check doesn't judge yet, which the Reviewer judges in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShadowRule {
    pub check: &'static str,
    pub rule: &'static str,
}

/// The rules whose checks are in shadow mode, for the Reviewer's brief.
pub fn shadow_rules() -> Vec<ShadowRule> {
    CHECKS
        .iter()
        .filter(|check| mode_of(check) == Mode::Shadow)
        .map(|check| ShadowRule {
            check: check.name,
            rule: check.rule,
        })
        .collect()
}

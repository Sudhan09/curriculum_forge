//! Runs every exact check as a pure function, each with its mode (judging or shadow).

mod accepted;
mod answers;
mod banned;
mod coverage;
mod flow;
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

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{self, AssertUnwindSafe};
use std::time::{Duration, Instant};

use course::{Course, PackageId, TaughtTerm, ToneRule, WeekPlan};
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

/// What every check reads: the course's rules and the package's committed files with their hashes.
#[derive(Clone, Debug)]
pub struct CheckInputs {
    pub line_targets: BTreeMap<String, u32>,
    /// The package's week plan, when the course has one for it.
    pub plan: Option<WeekPlan>,
    /// replay/report.json for these files, which Output replay reads; it is never one of the judged files.
    pub report: Vec<u8>,
    /// The course is a proof course, whose weeks have accepted text to keep out of every job.
    pub proof: bool,
    /// The topic index's terms that a later week first teaches.
    pub later_terms: Vec<TaughtTerm>,
    /// Each of the package's jobs' manifest.json, by job id; never judged files.
    pub manifests: BTreeMap<String, Vec<u8>>,
    /// The course's tone lint, which Banned content applies.
    pub tone_lint: Vec<ToneRule>,
    /// Each package's calendar week, by id, which sets the codes a learner may see.
    pub calendars: BTreeMap<String, u32>,
    /// What links may name in each earlier week's documents, by the document's link name.
    pub earlier: BTreeMap<String, BTreeSet<String>>,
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
        let calendars = course
            .curriculum()
            .iter()
            .filter_map(|entry| PackageId::parse(course, &entry.id).ok())
            .filter_map(|id| course.week_plan(&id).map(|p| (p.id.clone(), p.calendar)))
            .collect();
        CheckInputs {
            line_targets,
            plan: None,
            report: Vec::new(),
            proof: course.settings().proof,
            later_terms: Vec::new(),
            manifests: BTreeMap::new(),
            tone_lint: course.tone_lint().to_vec(),
            calendars,
            earlier: BTreeMap::new(),
            files,
            hashes,
        }
    }

    /// One package's inputs: its files, its week plan, the terms later weeks teach and earlier weeks' link targets.
    pub fn for_package(
        course: &Course,
        id: &PackageId,
        files: BTreeMap<String, Vec<u8>>,
    ) -> CheckInputs {
        let mut inputs = CheckInputs::new(course, files).with_plan(course.week_plan(id));
        inputs.later_terms = course.terms_after(id).unwrap_or_default();
        let prior = course.prior_for(id).unwrap_or_default();
        inputs.earlier = prior
            .weeks
            .iter()
            .flat_map(|week| {
                week.documents
                    .iter()
                    .map(|(kind, text)| (links::link_name(&week.id, kind), links::anchors(text)))
            })
            .collect();
        inputs
    }

    /// The same inputs with the package's week plan, which sets its line targets from the study days.
    #[must_use]
    pub fn with_plan(mut self, plan: Option<&WeekPlan>) -> CheckInputs {
        if let Some(plan) = plan {
            let days: u32 = plan
                .days
                .iter()
                .map(|d| {
                    if matches!(d.weekday.as_str(), "Sat" | "Sun") {
                        WEEKEND_LINES
                    } else {
                        STUDY_LINES
                    }
                })
                .sum();
            if days > 0 {
                self.line_targets = BTreeMap::from([
                    ("theory".to_string(), days),
                    ("practical".to_string(), days),
                ]);
            }
        }
        self.plan = plan.cloned();
        self
    }

    /// The same inputs with the replay report the Record step made for these files.
    #[must_use]
    pub fn with_report(mut self, report: Vec<u8>) -> CheckInputs {
        self.report = report;
        self
    }

    /// The same inputs with the package's job manifests, which No accepted text reads.
    #[must_use]
    pub fn with_manifests(mut self, manifests: BTreeMap<String, Vec<u8>>) -> CheckInputs {
        self.manifests = manifests;
        self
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
    /// The rule in words, for the Reviewer's brief while the check is in shadow mode.
    pub rule: &'static str,
    pub source: &'static str,
    pub rule_data: fn(&CheckInputs) -> String,
    pub run: fn(&CheckInputs) -> Vec<CheckFinding>,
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
        implementation_hash: hash(check.source.as_bytes()),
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

/// Each check's current version: the hashes of its code and of the rule data the course gives it for the package.
pub fn versions(course: &Course, id: Option<&PackageId>) -> BTreeMap<String, (String, String)> {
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
                (hash(check.source.as_bytes()), rule),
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

impl CheckRecord {
    /// Whether this record lets its check judge: at least 10 texts, right more often than Sol, faster, on this code.
    pub fn beats_sol(&self, implementation_hash: &str) -> bool {
        self.mode == Mode::Judging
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
        .map(|check| (check.name.to_string(), hash(check.source.as_bytes())))
        .collect()
}

/// A check judges only while its record beats Sol on its current code; otherwise it is shadow.
fn mode_of(check: &Check) -> Mode {
    let current = hash(check.source.as_bytes());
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

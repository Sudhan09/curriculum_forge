//! What every check reads, and how a file's hash is written; each check's implementation hash covers this file.

use std::collections::{BTreeMap, BTreeSet};

use course::{Course, PackageId, TaughtTerm, ToneRule, WeekPlan};
use sha2::{Digest, Sha256};

use crate::{STUDY_LINES, WEEKEND_LINES, links};

/// What every check reads: the course's rules and the package's committed files with their hashes.
#[derive(Clone, Debug)]
pub struct CheckInputs {
    pub line_targets: BTreeMap<String, u32>,
    /// The package's week plan, when the course has one for it.
    pub plan: Option<WeekPlan>,
    /// replay/report.json for these files, which Output replay and Links read; the engine adds its hash to `hashes`.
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

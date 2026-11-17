//! Helpers the package's step tests share: a fixture package, check reports, Reviewer findings and repairs.
#![allow(dead_code, reason = "each test file uses only some helpers")]
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use course::{Course, PackageId};
use package::{
    Action, AdmissionFacts, ConditionStatus, Examination, Package, Phase, Recordings, Repair,
    RepairMark, ReviewVerdict, SessionOutcome, StepOutcome, Verdict,
};
use serde_json::json;

pub fn session(pairs: &[(&str, &str)]) -> SessionOutcome {
    SessionOutcome {
        files: pairs
            .iter()
            .map(|(p, t)| ((*p).to_string(), t.as_bytes().to_vec()))
            .collect(),
    }
}

pub fn open() -> (testkit::TempDir, Course, PackageId) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    (dir, course, id)
}

/// Applies clean outcomes until the package's next action is Examine.
pub fn written(package: &mut Package) {
    written_until(package, &Action::Examine);
}

/// Applies clean outcomes until the package's next action is this one.
pub fn written_until(package: &mut Package, stop: &Action) {
    while package.next_action() != *stop {
        let outcome = match package.next_action() {
            Action::Plan => StepOutcome::Planned {
                brief: b"{}".to_vec(),
            },
            Action::WriteCode => {
                StepOutcome::Session(session(&[("code/double.py", "print(2 * 3)\n")]))
            }
            Action::Record => StepOutcome::Recorded(Recordings {
                runs: BTreeMap::from([("a".repeat(64), br#"{"exit_code": 0}"#.to_vec())]),
            }),
            Action::WriteDocument(kind) => StepOutcome::Session(session(&[(
                &format!("drafts/{kind}.md"),
                &format!("# {kind}\n"),
            )])),
            Action::Coach => StepOutcome::Session(session(&[])),
            other => panic!("{other:?} before Examine"),
        };
        package.apply(outcome).expect("a writing step applies");
    }
}

/// The code and drafts committed now, as a check report's judged hashes.
pub fn judged(package: &Package) -> serde_json::Value {
    package
        .state()
        .index
        .iter()
        .filter(|(p, _)| p.starts_with("code/") || p.starts_with("drafts/"))
        .map(|(p, h)| (p.clone(), json!(h)))
        .collect::<serde_json::Map<_, _>>()
        .into()
}

/// A check report on the files committed now; each finding names its document.
pub fn report(package: &Package, check: &str, mode: &str, documents: &[&str]) -> Vec<u8> {
    let findings: Vec<_> = documents
        .iter()
        .map(|d| json!({"document": d, "what": format!("{d} is too short"), "fix": "add lines"}))
        .collect();
    json!({
        "schema": 1,
        "check": check,
        "implementation_hash": "i",
        "rule_data_hash": "r",
        "mode": mode,
        "judged": judged(package),
        "passed": findings.is_empty(),
        "findings": findings,
    })
    .to_string()
    .into_bytes()
}

pub fn reviewer_finding(section: &str) -> String {
    json!({
        "document": "theory",
        "section": section,
        "rule": "correctness",
        "what": "the sum is wrong",
        "fix": "fix the sum"
    })
    .to_string()
}

/// A package examined with the given reports and Reviewer findings, then merged.
pub fn merged(package: &mut Package, reports: &[(&str, &str, &[&str])], findings: Vec<String>) {
    written(package);
    let reports = reports
        .iter()
        .map(|(check, mode, docs)| ((*check).to_string(), report(package, check, mode, docs)))
        .collect();
    package
        .apply(StepOutcome::Examined(Examination {
            reports,
            findings,
            ..Default::default()
        }))
        .expect("examine");
    package.apply(StepOutcome::Merged).expect("merge");
}

pub fn repair_all(package: &mut Package, text: &str) {
    let marks = package
        .conditions()
        .iter()
        .filter(|c| c.status == ConditionStatus::Open)
        .map(|c| RepairMark {
            number: c.number,
            evidence: "fixed".to_string(),
            withdraw: false,
        })
        .collect();
    package
        .apply(StepOutcome::Repaired(Repair {
            files: BTreeMap::from([("drafts/theory.md".to_string(), text.as_bytes().to_vec())]),
            marks,
        }))
        .expect("repair");
}

pub fn status(package: &Package, number: u32) -> ConditionStatus {
    package
        .conditions()
        .iter()
        .find(|c| c.number == number)
        .map(|c| c.status)
        .expect("the condition exists")
}

pub fn verdict(number: u32, verdict: Verdict) -> ReviewVerdict {
    ReviewVerdict {
        number,
        verdict,
        evidence: "line 3".to_string(),
    }
}

/// A package examined clean, accepted and certified, so it is Ready.
pub fn ready(course: &Course, package: &mut Package) {
    written(package);
    let reports = BTreeMap::from([(
        "lines".to_string(),
        report(package, "lines", "judging", &[]),
    )]);
    package
        .apply(StepOutcome::Examined(Examination {
            reports,
            findings: Vec::new(),
            ..Default::default()
        }))
        .expect("examine");
    package.apply(StepOutcome::Merged).expect("merge");
    package.apply(StepOutcome::Accepted).expect("accept");
    let documents = package::DOCUMENTS
        .iter()
        .map(|kind| ((*kind).to_string(), format!("# {kind}\n")))
        .collect();
    let page = page::build(course, &documents).expect("the page verifies");
    package
        .apply(StepOutcome::Certified { page })
        .expect("certify");
    assert_eq!(package.status().phase, Phase::Ready);
}

/// A package committed at 1000 seconds with a 60-minute tailoring window.
pub fn committed() -> (testkit::TempDir, Course, PackageId, Package) {
    let (dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    ready(&course, &mut package);
    package.request().expect("the learner asks");
    package
        .apply(StepOutcome::Admission(AdmissionFacts {
            lab_images_present: true,
            runs_replay: true,
            disk_has_room: true,
        }))
        .expect("admit");
    package
        .apply(StepOutcome::Committed {
            at_unix: 1_000,
            tailor_minutes: 60,
        })
        .expect("commit");
    assert_eq!(package.status().phase, Phase::Committed);
    (dir, course, id, package)
}

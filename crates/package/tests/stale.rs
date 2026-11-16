//! The dependency map makes stale exactly what a change touches, and a check report counts only while it is current.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

mod common;

use std::collections::BTreeMap;

use common::{merged, open, report, reviewer_finding, written};
use package::{Action, CheckVersion, Closure, Package, Repair, RepairMark, StepOutcome};

fn repair(package: &mut Package, path: &str, text: &str) {
    package
        .apply(StepOutcome::Repaired(Repair {
            files: BTreeMap::from([(path.to_string(), text.as_bytes().to_vec())]),
            marks: vec![RepairMark {
                number: 1,
                evidence: "fixed".to_string(),
            }],
        }))
        .expect("repair");
}

fn versions(implementation_hash: &str) -> BTreeMap<String, CheckVersion> {
    BTreeMap::from([(
        "lines".to_string(),
        CheckVersion {
            implementation_hash: implementation_hash.to_string(),
            rule_data_hash: "r".to_string(),
        },
    )])
}

#[test]
fn changed_code_makes_its_documents_and_visualizations_stale() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(
        &mut package,
        &[("lines", "judging", &[])],
        vec![reviewer_finding("Concept 1")],
    );
    assert_eq!(
        package.stale(),
        package::Stale::default(),
        "nothing is stale yet"
    );
    repair(&mut package, "code/double.py", "print(3 * 2)\n");
    let stale = package.stale();
    assert!(stale.recordings);
    assert!(stale.visualizations);
    assert_eq!(stale.documents, vec!["theory", "practical", "answers"]);
    assert_eq!(stale.checks, vec!["lines"]);
    assert_eq!(
        package.next_action(),
        Action::Record,
        "the changed code is recorded again first"
    );
}

#[test]
fn changed_practical_makes_answers_stale() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    repair(&mut package, "drafts/practical.md", "# practical\nfixed\n");
    let stale = package.stale();
    assert!(!stale.recordings);
    assert_eq!(stale.documents, vec!["answers"]);
}

#[test]
fn an_upgraded_check_reruns_on_an_unchanged_document() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[("lines", "judging", &[])], Vec::new());
    package.use_check_versions(versions("i"));
    assert_eq!(package.next_action(), Action::Accept);
    package.use_check_versions(versions("i2"));
    assert_eq!(package.stale().checks, vec!["lines"]);
    assert_eq!(
        package.next_action(),
        Action::Close,
        "the upgraded check runs again"
    );
    let fresh = String::from_utf8(report(&package, "lines", "judging", &[]))
        .expect("UTF-8")
        .replace(
            "\"implementation_hash\":\"i\"",
            "\"implementation_hash\":\"i2\"",
        );
    package
        .apply(StepOutcome::Closed(Closure {
            reports: BTreeMap::from([("lines".to_string(), fresh.into_bytes())]),
            ..Closure::default()
        }))
        .expect("close");
    assert_eq!(package.next_action(), Action::Accept);
}

#[test]
fn a_current_check_with_no_report_must_run() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    written(&mut package);
    package
        .apply(StepOutcome::Examined(package::Examination::default()))
        .expect("examine");
    package.apply(StepOutcome::Merged).expect("merge");
    package.use_check_versions(versions("i"));
    assert!(!package.checks_pass_now());
    assert_eq!(package.stale().checks, vec!["lines"]);
}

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
                withdraw: false,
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
            mode: "judging".to_string(),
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
fn a_report_made_in_shadow_stops_counting_once_its_check_judges() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(
        &mut package,
        &[("lines", "shadow", &["theory"])],
        Vec::new(),
    );
    let mut shadow = versions("i");
    shadow.get_mut("lines").expect("lines").mode = "shadow".to_string();
    package.use_check_versions(shadow);
    assert!(package.stale().checks.is_empty());
    package.use_check_versions(versions("i"));
    assert_eq!(
        package.stale().checks,
        vec!["lines"],
        "the check judges now"
    );
    assert!(!package.checks_pass_now());
}

#[test]
fn a_report_counts_only_with_the_replay_report_it_judged() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    written(&mut package);
    package
        .apply(StepOutcome::Examined(package::Examination {
            reports: BTreeMap::from([(
                "lines".to_string(),
                report(&package, "lines", "judging", &[]),
            )]),
            report: b"{\"samples\": 1}\n".to_vec(),
            ..Default::default()
        }))
        .expect("examine");
    package.use_check_versions(versions("i"));
    assert_eq!(
        package.stale().checks,
        vec!["lines"],
        "it judged no replay report, and one is committed now"
    );
}

#[test]
fn a_report_counts_only_while_the_evidence_it_names_is_current() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    written(&mut package);
    let mut made: serde_json::Value =
        serde_json::from_slice(&report(&package, "lines", "judging", &[])).expect("JSON");
    made["judged"]["sessions/manifests"] = "m1".into();
    package
        .apply(StepOutcome::Examined(package::Examination {
            reports: BTreeMap::from([("lines".to_string(), made.to_string().into_bytes())]),
            ..Default::default()
        }))
        .expect("examine");
    package.use_check_versions(versions("i"));
    let evidence =
        |hash: &str| BTreeMap::from([("sessions/manifests".to_string(), hash.to_string())]);
    package.use_evidence(evidence("m1"));
    assert!(package.stale().checks.is_empty());
    package.use_evidence(evidence("m2"));
    assert_eq!(
        package.stale().checks,
        vec!["lines"],
        "a job's manifest changed"
    );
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

#[test]
fn a_document_made_from_older_runs_is_a_condition_until_it_is_refreshed() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    repair(&mut package, "code/double.py", "print(3 * 2)\n");
    assert_eq!(package.next_action(), Action::Record);
    package
        .apply(StepOutcome::Recorded(package::Recordings {
            runs: BTreeMap::from([("b".repeat(64), br#"{"exit_code": 0, "out": "6"}"#.to_vec())]),
        }))
        .expect("record again");
    assert_eq!(package.next_action(), Action::Close);
    package
        .apply(StepOutcome::Closed(Closure {
            verdicts: vec![common::verdict(1, package::Verdict::Fixed)],
            ..Closure::default()
        }))
        .expect("close");
    let dependency: Vec<_> = package
        .conditions()
        .into_iter()
        .filter(|c| c.finding.source == package::DEPENDENCY)
        .collect();
    assert_eq!(dependency.len(), 3, "one per stale document");
    assert_eq!(package.next_action(), Action::Repair);
    let marks = dependency
        .iter()
        .map(|c| RepairMark {
            number: c.number,
            evidence: "outputs updated".to_string(),
            withdraw: false,
        })
        .collect();
    let files = package::DOCUMENTS
        .iter()
        .map(|kind| {
            (
                format!("drafts/{kind}.md"),
                format!("# {kind}\nprints 6\n").into_bytes(),
            )
        })
        .collect();
    package
        .apply(StepOutcome::Repaired(Repair { files, marks }))
        .expect("refresh the documents");
    assert!(package.stale().documents.is_empty());
    package
        .apply(StepOutcome::Closed(Closure::default()))
        .expect("close");
    assert!(
        package
            .conditions()
            .iter()
            .filter(|c| c.finding.source == package::DEPENDENCY)
            .all(|c| c.status == package::ConditionStatus::Closed)
    );
    assert_eq!(package.next_action(), Action::Accept);
}

#[test]
fn an_unchanged_document_handed_in_again_clears_its_dependency_condition() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    repair(&mut package, "code/double.py", "print(3 * 2)\n");
    assert_eq!(package.next_action(), Action::Record);
    package
        .apply(StepOutcome::Recorded(package::Recordings {
            runs: BTreeMap::from([("b".repeat(64), br#"{"exit_code": 0, "out": "6"}"#.to_vec())]),
        }))
        .expect("record again");
    assert_eq!(package.next_action(), Action::Close);
    package
        .apply(StepOutcome::Closed(Closure {
            verdicts: vec![common::verdict(1, package::Verdict::Fixed)],
            ..Closure::default()
        }))
        .expect("close");
    let dependency: Vec<_> = package
        .conditions()
        .into_iter()
        .filter(|c| c.finding.source == package::DEPENDENCY)
        .collect();
    assert_eq!(dependency.len(), 3, "one per stale document");
    assert_eq!(package.next_action(), Action::Repair);
    let marks = dependency
        .iter()
        .map(|c| RepairMark {
            number: c.number,
            evidence: "outputs updated".to_string(),
            withdraw: false,
        })
        .collect();
    let files = package::DOCUMENTS
        .iter()
        .map(|kind| {
            (
                format!("drafts/{kind}.md"),
                format!("# {kind}\n").into_bytes(),
            )
        })
        .collect();
    package
        .apply(StepOutcome::Repaired(Repair { files, marks }))
        .expect("refresh the documents");
    assert!(package.stale().documents.is_empty());
    package
        .apply(StepOutcome::Closed(Closure::default()))
        .expect("close");
    assert!(
        package
            .conditions()
            .iter()
            .filter(|c| c.finding.source == package::DEPENDENCY)
            .all(|c| c.status == package::ConditionStatus::Closed)
    );
    assert_eq!(package.next_action(), Action::Accept);
}

#[test]
fn a_check_step_keeps_the_replay_report_its_checks_judged() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    written(&mut package);
    package
        .apply(StepOutcome::Examined(package::Examination {
            report: b"{\"samples\": 1}\n".to_vec(),
            ..Default::default()
        }))
        .expect("examine");
    assert_eq!(
        package.read(package::REPORT).as_deref(),
        Some(&b"{\"samples\": 1}\n"[..])
    );
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    repair(&mut package, "drafts/theory.md", "# Theory\n\nFixed.\n");
    package
        .apply(StepOutcome::Closed(Closure {
            report: b"{\"samples\": 2}\n".to_vec(),
            ..Closure::default()
        }))
        .expect("close");
    assert_eq!(
        package.read(package::REPORT).as_deref(),
        Some(&b"{\"samples\": 2}\n"[..]),
        "each check step keeps the report it judged with"
    );
}

#[test]
fn two_sections_one_check_flags_become_two_conditions() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    written(&mut package);
    let finding = |section: &str| serde_json::json!({"document": "theory", "section": section, "what": "Words: too long", "fix": "say less"});
    let report = serde_json::json!({
        "schema": 1,
        "check": "words",
        "implementation_hash": "i",
        "rule_data_hash": "r",
        "mode": "judging",
        "judged": {},
        "passed": false,
        "findings": [finding("Concept 1"), finding("Concept 2"), finding("Concept 1")],
    });
    package
        .apply(StepOutcome::Examined(package::Examination {
            reports: BTreeMap::from([("words".to_string(), report.to_string().into_bytes())]),
            ..Default::default()
        }))
        .expect("examine");
    package.apply(StepOutcome::Merged).expect("merge");
    let sections: Vec<String> = package
        .conditions()
        .iter()
        .map(|c| c.finding.section.clone())
        .collect();
    assert_eq!(sections, ["Concept 1", "Concept 2"]);
}

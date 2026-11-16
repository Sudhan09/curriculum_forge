//! next_action rows 6 to 11, and how Merge, Repair, Close and Second review move conditions.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use course::{Course, PackageId};
use package::{
    Action, Closure, ConditionStatus, Examination, Package, Recordings, Repair, RepairMark,
    ReviewVerdict, SecondOpinion, SessionOutcome, StepOutcome, Verdict,
};
use serde_json::json;

fn session(pairs: &[(&str, &str)]) -> SessionOutcome {
    SessionOutcome {
        files: pairs
            .iter()
            .map(|(p, t)| ((*p).to_string(), t.as_bytes().to_vec()))
            .collect(),
    }
}

fn open() -> (testkit::TempDir, Course, PackageId) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    (dir, course, id)
}

/// Applies clean outcomes until the package's next action is Examine.
fn written(package: &mut Package) {
    while package.next_action() != Action::Examine {
        let outcome = match package.next_action() {
            Action::Plan => StepOutcome::Planned {
                brief: b"{}".to_vec(),
            },
            Action::WriteCode => {
                StepOutcome::Session(session(&[("code/double.py", "print(2 * 3)\n")]))
            }
            Action::Record => StepOutcome::Recorded(Recordings {
                runs: BTreeMap::from([("a".repeat(64), b"{}".to_vec())]),
            }),
            Action::WriteDocument(kind) => StepOutcome::Session(session(&[(
                &format!("drafts/{kind}.md"),
                &format!("# {kind}\n"),
            )])),
            other => panic!("{other:?} before Examine"),
        };
        package.apply(outcome).expect("a writing step applies");
    }
}

/// The code and drafts committed now, as a check report's judged hashes.
fn judged(package: &Package) -> serde_json::Value {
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
fn report(package: &Package, check: &str, mode: &str, documents: &[&str]) -> Vec<u8> {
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

fn reviewer_finding(section: &str) -> String {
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
fn merged(package: &mut Package, reports: &[(&str, &str, &[&str])], findings: Vec<String>) {
    written(package);
    let reports = reports
        .iter()
        .map(|(check, mode, docs)| ((*check).to_string(), report(package, check, mode, docs)))
        .collect();
    package
        .apply(StepOutcome::Examined(Examination { reports, findings }))
        .expect("examine");
    package.apply(StepOutcome::Merged).expect("merge");
}

fn repair_all(package: &mut Package, text: &str) {
    let marks = package
        .conditions()
        .iter()
        .filter(|c| c.status == ConditionStatus::Open)
        .map(|c| RepairMark {
            number: c.number,
            evidence: "fixed".to_string(),
        })
        .collect();
    package
        .apply(StepOutcome::Repaired(Repair {
            files: BTreeMap::from([("drafts/theory.md".to_string(), text.as_bytes().to_vec())]),
            marks,
        }))
        .expect("repair");
}

fn status(package: &Package, number: u32) -> ConditionStatus {
    package
        .conditions()
        .iter()
        .find(|c| c.number == number)
        .map(|c| c.status)
        .expect("the condition exists")
}

fn verdict(number: u32, verdict: Verdict) -> ReviewVerdict {
    ReviewVerdict {
        number,
        verdict,
        evidence: "line 3".to_string(),
    }
}

#[test]
fn next_action_row_6() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    written(&mut package);
    assert_eq!(package.next_action(), Action::Examine);
}

#[test]
fn next_action_row_7() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    written(&mut package);
    package
        .apply(StepOutcome::Examined(Examination::default()))
        .expect("examine");
    assert_eq!(package.next_action(), Action::Merge);
}

#[test]
fn next_action_row_8() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 2")]);
    let conditions = package.conditions();
    assert_eq!(conditions.len(), 1);
    assert_eq!(conditions[0].label(), "C1");
    assert_eq!(
        conditions[0].finding.id.as_str(),
        "reviewer/theory/concept-2/correctness"
    );
    assert_eq!(package.next_action(), Action::Repair);
}

#[test]
fn next_action_row_9() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 2")]);
    repair_all(&mut package, "# theory\nfixed\n");
    assert_eq!(status(&package, 1), ConditionStatus::SelfVerified);
    assert_eq!(package.next_action(), Action::Close);
}

#[test]
fn next_action_row_10() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(
        &mut package,
        &[],
        vec![reviewer_finding("Concept 1"), reviewer_finding("Concept 2")],
    );
    let marks = vec![RepairMark {
        number: 1,
        evidence: "fixed".to_string(),
    }];
    package
        .apply(StepOutcome::Repaired(Repair {
            files: BTreeMap::from([("drafts/theory.md".to_string(), b"# theory\n1\n".to_vec())]),
            marks,
        }))
        .expect("repair");
    assert_eq!(
        package.next_action(),
        Action::Repair,
        "an open condition is repaired before any closure"
    );
    let marks = vec![RepairMark {
        number: 2,
        evidence: "fixed".to_string(),
    }];
    package
        .apply(StepOutcome::Repaired(Repair {
            files: BTreeMap::from([("drafts/theory.md".to_string(), b"# theory\n2\n".to_vec())]),
            marks,
        }))
        .expect("repair");
    package
        .apply(StepOutcome::Closed(Closure {
            reports: BTreeMap::new(),
            verdicts: vec![verdict(1, Verdict::Fixed), verdict(2, Verdict::Withdraw)],
        }))
        .expect("close");
    assert_eq!(status(&package, 1), ConditionStatus::Closed);
    assert_eq!(status(&package, 2), ConditionStatus::WithdrawalProposed);
    assert_eq!(package.next_action(), Action::SecondReview);
}

#[test]
fn next_action_row_11() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 2")]);
    repair_all(&mut package, "# theory\nfixed\n");
    package
        .apply(StepOutcome::Closed(Closure {
            reports: BTreeMap::new(),
            verdicts: vec![verdict(1, Verdict::Fixed)],
        }))
        .expect("close");
    assert_eq!(status(&package, 1), ConditionStatus::Closed);
    assert_eq!(package.next_action(), Action::Accept);
}

#[test]
fn a_failed_judging_check_is_frozen_but_a_shadow_one_is_not() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(
        &mut package,
        &[
            ("lines", "judging", &["theory"]),
            ("words", "shadow", &["practical"]),
        ],
        Vec::new(),
    );
    let conditions = package.conditions();
    assert_eq!(conditions.len(), 1);
    assert_eq!(conditions[0].finding.id.as_str(), "lines/theory//lines");
    assert!(conditions[0].finding.from_check());
}

#[test]
fn a_check_condition_closes_only_when_its_check_passes() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(
        &mut package,
        &[("lines", "judging", &["theory"])],
        Vec::new(),
    );
    repair_all(&mut package, "# theory\nlonger\n");
    let failing = report(&package, "lines", "judging", &["theory"]);
    package
        .apply(StepOutcome::Closed(Closure {
            reports: BTreeMap::from([("lines".to_string(), failing)]),
            verdicts: vec![verdict(1, Verdict::Fixed)],
        }))
        .expect("close");
    let c1 = &package.conditions()[0];
    assert_eq!(
        c1.status,
        ConditionStatus::Open,
        "a Reviewer's word can't close a check's condition"
    );
    assert_eq!(c1.tries, 1);
    repair_all(&mut package, "# theory\nlonger still\n");
    let passing = report(&package, "lines", "judging", &[]);
    package
        .apply(StepOutcome::Closed(Closure {
            reports: BTreeMap::from([("lines".to_string(), passing)]),
            verdicts: Vec::new(),
        }))
        .expect("close");
    assert_eq!(status(&package, 1), ConditionStatus::Closed);
    assert_eq!(package.next_action(), Action::Accept);
}

#[test]
fn still_open_or_no_verdict_sends_a_condition_back_with_a_try() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(
        &mut package,
        &[],
        vec![reviewer_finding("Concept 1"), reviewer_finding("Concept 2")],
    );
    repair_all(&mut package, "# theory\nfixed\n");
    package
        .apply(StepOutcome::Closed(Closure {
            reports: BTreeMap::new(),
            verdicts: vec![verdict(1, Verdict::StillOpen)],
        }))
        .expect("close");
    for c in package.conditions() {
        assert_eq!(c.status, ConditionStatus::Open, "{}", c.label());
        assert_eq!(c.tries, 1, "{}", c.label());
    }
    assert_eq!(package.next_action(), Action::Repair);
}

#[test]
fn a_withdrawal_needs_the_second_reviewer_to_agree() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(
        &mut package,
        &[],
        vec![reviewer_finding("Concept 1"), reviewer_finding("Concept 2")],
    );
    repair_all(&mut package, "# theory\nfixed\n");
    package
        .apply(StepOutcome::Closed(Closure {
            reports: BTreeMap::new(),
            verdicts: vec![verdict(1, Verdict::Withdraw), verdict(2, Verdict::Withdraw)],
        }))
        .expect("close");
    package
        .apply(StepOutcome::SecondReviewed(vec![
            SecondOpinion {
                number: 1,
                agrees: true,
                evidence: "the sum was right".to_string(),
            },
            SecondOpinion {
                number: 2,
                agrees: false,
                evidence: "the sum is still wrong".to_string(),
            },
        ]))
        .expect("second review");
    assert_eq!(status(&package, 1), ConditionStatus::Withdrawn);
    assert_eq!(status(&package, 2), ConditionStatus::Open);
    assert_eq!(package.next_action(), Action::Repair);
}

#[test]
fn a_new_check_failure_at_closure_becomes_a_new_condition() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 2")]);
    repair_all(&mut package, "# theory\nfixed\n");
    let failing = report(&package, "lines", "judging", &["practical"]);
    package
        .apply(StepOutcome::Closed(Closure {
            reports: BTreeMap::from([("lines".to_string(), failing)]),
            verdicts: vec![verdict(1, Verdict::Fixed)],
        }))
        .expect("close");
    let conditions = package.conditions();
    assert_eq!(conditions.len(), 2);
    assert_eq!(conditions[1].label(), "C2");
    assert_eq!(conditions[1].finding.id.as_str(), "lines/practical//lines");
    assert_eq!(package.next_action(), Action::Repair);
}

#[test]
fn a_check_not_passed_on_this_exact_version_is_rerun_before_accept() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 2")]);
    repair_all(&mut package, "# theory\nfixed\n");
    let stale = json!({
        "mode": "judging",
        "passed": true,
        "judged": {"drafts/theory.md": "an older hash"},
        "findings": []
    })
    .to_string()
    .into_bytes();
    package
        .apply(StepOutcome::Closed(Closure {
            reports: BTreeMap::from([("lines".to_string(), stale)]),
            verdicts: vec![verdict(1, Verdict::Fixed)],
        }))
        .expect("close");
    assert!(!package.checks_pass_now());
    assert_eq!(package.next_action(), Action::Close);
    let fresh = report(&package, "lines", "judging", &[]);
    package
        .apply(StepOutcome::Closed(Closure {
            reports: BTreeMap::from([("lines".to_string(), fresh)]),
            verdicts: Vec::new(),
        }))
        .expect("close");
    assert_eq!(package.next_action(), Action::Accept);
}

#[test]
fn a_repair_that_changes_nothing_verifies_nothing() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 2")]);
    repair_all(&mut package, "# theory\n");
    assert_eq!(status(&package, 1), ConditionStatus::Open);
    assert_eq!(package.next_action(), Action::Repair);
}

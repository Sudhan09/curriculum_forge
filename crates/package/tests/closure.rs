//! Closure judges only self-verified conditions against the newest repair's diff.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

mod common;

use std::collections::BTreeMap;

use common::{merged, open, repair_all, reviewer_finding, status, verdict};
use package::{
    Closure, ConditionStatus, Examination, Package, Repair, RepairMark, ReviewVerdict, StepOutcome,
    Verdict,
};
use serde_json::json;

fn paths(package: &Package) -> Vec<String> {
    package.closure_diff().into_iter().map(|c| c.path).collect()
}

fn regression(document: &str, rule: &str, evidence: &str) -> String {
    json!({
        "document": document,
        "section": "Concept 3",
        "rule": rule,
        "what": "the repair broke the example",
        "fix": "restore the example",
        "evidence": evidence
    })
    .to_string()
}

fn close(package: &mut Package, verdicts: Vec<ReviewVerdict>, findings: Vec<String>) {
    package
        .apply(StepOutcome::Closed(Closure {
            reports: BTreeMap::new(),
            verdicts,
            findings,
            ..Closure::default()
        }))
        .expect("close");
}

fn repair(package: &mut Package, path: &str, text: &str, numbers: &[u32]) {
    package
        .apply(StepOutcome::Repaired(Repair {
            files: BTreeMap::from([(path.to_string(), text.as_bytes().to_vec())]),
            marks: numbers
                .iter()
                .map(|n| RepairMark {
                    number: *n,
                    evidence: "fixed".to_string(),
                    withdraw: false,
                })
                .collect(),
        }))
        .expect("repair");
}

#[test]
fn closure_judges_only_self_verified_conditions_and_the_diff() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    assert!(package.closure_diff().is_empty(), "merge sets the base");
    repair_all(&mut package, "# theory\nfixed\n");
    let diff = package.closure_diff();
    assert_eq!(paths(&package), vec!["drafts/theory.md"]);
    assert_eq!(diff[0].before.as_deref(), Some(&b"# theory\n"[..]));
    assert_eq!(diff[0].after.as_deref(), Some(&b"# theory\nfixed\n"[..]));
    close(
        &mut package,
        vec![verdict(1, Verdict::Fixed), verdict(9, Verdict::StillOpen)],
        Vec::new(),
    );
    assert_eq!(status(&package, 1), ConditionStatus::Closed);
    assert_eq!(package.conditions().len(), 1);
    assert!(package.closure_diff().is_empty(), "closure moves the base");
}

/// Examined with the given replay report and one Reviewer finding, merged, then repaired.
fn repaired_after_report(package: &mut Package, report: &str) {
    common::written(package);
    package
        .apply(StepOutcome::Examined(Examination {
            findings: vec![reviewer_finding("Concept 1")],
            report: report.as_bytes().to_vec(),
            ..Examination::default()
        }))
        .expect("examine");
    package.apply(StepOutcome::Merged).expect("merge");
    repair_all(package, "# theory\nfixed\n");
}

fn closed_with_report(package: &mut Package, report: &str) {
    package
        .apply(StepOutcome::Closed(Closure {
            verdicts: vec![verdict(1, Verdict::Fixed)],
            report: report.as_bytes().to_vec(),
            ..Closure::default()
        }))
        .expect("close");
}

#[test]
fn a_report_remade_from_the_same_files_is_no_closure_change() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    repaired_after_report(
        &mut package,
        "{\"tests\": [{\"exit_code\": 0, \"output\": \"1 passed in 0.31s\"}]}",
    );
    closed_with_report(
        &mut package,
        "{\"tests\": [{\"exit_code\": 0, \"output\": \"warning at 0x7f3a 1 passed in 12.07s\"}]}",
    );
    assert!(
        package.closure_diff().is_empty(),
        "only the report's timings changed: {:?}",
        paths(&package)
    );
}

#[test]
fn a_remade_report_with_a_new_failure_is_a_closure_change() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    repaired_after_report(
        &mut package,
        "{\"tests\": [{\"exit_code\": 0, \"output\": \"1 passed in 0.31s\"}]}",
    );
    closed_with_report(
        &mut package,
        "{\"tests\": [{\"exit_code\": 1, \"output\": \"1 failed in 0.31s\"}]}",
    );
    assert_eq!(paths(&package), vec!["replay/report.json"]);
}

#[test]
fn a_remade_report_whose_steady_sample_changes_is_a_closure_change() {
    let sample = |output: &str, varies: bool| {
        format!(
            "{{\"samples\": [{{\"line\": 3, \"shown\": \"6\", \"output\": \"{output}\", \"varies\": {varies}}}]}}"
        )
    };
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    repaired_after_report(&mut package, &sample("took 31 ms", true));
    closed_with_report(&mut package, &sample("took 12 ms", true));
    assert!(
        package.closure_diff().is_empty(),
        "a varying sample's digits are masked"
    );
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    repaired_after_report(&mut package, &sample("6", false));
    closed_with_report(&mut package, &sample("7", false));
    assert_eq!(paths(&package), vec!["replay/report.json"]);
}

#[test]
fn a_remade_report_ignores_the_output_of_a_sample_that_shows_none() {
    let sample = |output: &str, failed: bool| {
        format!(
            "{{\"samples\": [{{\"line\": 3, \"shown\": null, \"output\": \"{output}\", \"failed\": {failed}, \"varies\": false}}]}}"
        )
    };
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    repaired_after_report(&mut package, &sample("1 passed in 0.31s", false));
    closed_with_report(&mut package, &sample("1 passed in 0.52s", false));
    assert!(
        package.closure_diff().is_empty(),
        "no document shows that output"
    );
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    repaired_after_report(&mut package, &sample("1 passed in 0.31s", false));
    closed_with_report(&mut package, &sample("1 failed in 0.31s", true));
    assert_eq!(paths(&package), vec!["replay/report.json"]);
}

#[test]
fn a_reviewers_condition_marked_for_withdrawal_goes_to_closure() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(
        &mut package,
        &[("lines", "judging", &["theory"])],
        vec![reviewer_finding("Concept 1")],
    );
    let marks = package
        .conditions()
        .iter()
        .map(|c| RepairMark {
            number: c.number,
            evidence: "the lab has no network to measure it".to_string(),
            withdraw: true,
        })
        .collect();
    package
        .apply(StepOutcome::Repaired(Repair {
            files: BTreeMap::new(),
            marks,
        }))
        .expect("repair");
    for c in package.conditions() {
        let expected = if c.finding.from_check() {
            ConditionStatus::Open
        } else {
            ConditionStatus::SelfVerified
        };
        assert_eq!(c.status, expected, "{}", c.finding.source);
    }
}

#[test]
fn a_closed_condition_is_never_rechecked() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(
        &mut package,
        &[],
        vec![reviewer_finding("Concept 1"), reviewer_finding("Concept 2")],
    );
    repair_all(&mut package, "# theory\nround 1\n");
    close(
        &mut package,
        vec![verdict(1, Verdict::Fixed), verdict(2, Verdict::StillOpen)],
        Vec::new(),
    );
    let closed_log = package.conditions()[0].log.clone();
    repair(
        &mut package,
        "drafts/theory.md",
        "# theory\nround 2\n",
        &[2],
    );
    close(
        &mut package,
        vec![verdict(1, Verdict::StillOpen), verdict(2, Verdict::Fixed)],
        Vec::new(),
    );
    let c1 = &package.conditions()[0];
    assert_eq!(c1.status, ConditionStatus::Closed);
    assert_eq!(c1.log, closed_log, "a closed condition's log never changes");
    assert_eq!(status(&package, 2), ConditionStatus::Closed);
}

#[test]
fn a_regression_inside_the_diff_becomes_a_new_condition() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    repair_all(&mut package, "# theory\nfixed\n");
    close(
        &mut package,
        vec![verdict(1, Verdict::Fixed)],
        vec![
            regression("theory", "correctness", "fixed"),
            regression("theory", "", "fixed"),
            regression("theory", "correctness", ""),
            regression("theory", "clarity", "# theory"),
        ],
    );
    let conditions = package.conditions();
    assert_eq!(
        conditions.len(),
        2,
        "only a regression with its rule and evidence quoting a changed line counts"
    );
    assert_eq!(conditions[1].label(), "C2");
    assert_eq!(conditions[1].status, ConditionStatus::Open);
    assert_eq!(conditions[1].finding.evidence, "fixed");
}

#[test]
fn nothing_outside_the_diff_is_raised() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    repair_all(&mut package, "# theory\nfixed\n");
    close(
        &mut package,
        vec![verdict(1, Verdict::Fixed)],
        vec![
            regression("practical", "correctness", "step 2 is unclear"),
            regression("code/double.py", "correctness", "line 1 prints 6"),
        ],
    );
    assert_eq!(package.conditions().len(), 1);
}

#[test]
fn each_closure_starts_from_the_last_repair() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(
        &mut package,
        &[],
        vec![reviewer_finding("Concept 1"), reviewer_finding("Concept 2")],
    );
    repair(
        &mut package,
        "drafts/theory.md",
        "# theory\nround 1\n",
        &[1, 2],
    );
    close(
        &mut package,
        vec![verdict(1, Verdict::Fixed), verdict(2, Verdict::StillOpen)],
        Vec::new(),
    );
    repair(
        &mut package,
        "drafts/practical.md",
        "# practical\nround 2\n",
        &[2],
    );
    assert_eq!(
        paths(&package),
        vec!["drafts/practical.md"],
        "the theory change was judged by the first closure"
    );
}

#[test]
fn fixed_without_evidence_leaves_the_condition_open() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    repair_all(&mut package, "# theory\nfixed\n");
    let mut bare = verdict(1, Verdict::Fixed);
    bare.evidence = "  ".to_string();
    close(&mut package, vec![bare], Vec::new());
    assert_eq!(status(&package, 1), ConditionStatus::Open);
}

#[test]
fn a_damaged_committed_file_stops_the_package_from_opening() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    std::fs::write(package.dir().join("conditions.json"), "{}").expect("damage it");
    drop(package);
    assert!(matches!(
        Package::open(&course, &id),
        Err(package::PackageError::Data { .. })
    ));
}

#[test]
fn a_duplicated_line_counts_as_a_change() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    repair_all(&mut package, "# theory\n# theory\n");
    close(
        &mut package,
        vec![verdict(1, Verdict::Fixed)],
        vec![regression("theory", "correctness", "# theory")],
    );
    assert_eq!(
        package.conditions().len(),
        2,
        "the added copy of a line is part of the diff"
    );
}

#[test]
fn a_change_at_both_ends_of_a_long_document_leaves_its_middle_unchanged() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(
        &mut package,
        &[],
        vec![reviewer_finding("Concept 1"), reviewer_finding("Concept 2")],
    );
    let middle: String = (0..2_099).map(|n| format!("line {n}\n")).collect();
    repair_all(&mut package, &format!("first\n{middle}last\n"));
    close(
        &mut package,
        vec![verdict(1, Verdict::Fixed), verdict(2, Verdict::StillOpen)],
        Vec::new(),
    );
    repair(
        &mut package,
        "drafts/theory.md",
        &format!("FIRST\n{middle}LAST\n"),
        &[2],
    );
    close(
        &mut package,
        vec![verdict(2, Verdict::Fixed)],
        vec![regression("theory", "correctness", "line 1000")],
    );
    assert_eq!(
        package.conditions().len(),
        2,
        "a finding on an unchanged middle line is outside the diff"
    );
}

#[test]
fn conditions_lost_after_open_are_a_fault_not_a_clean_package() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    std::fs::remove_file(package.dir().join("conditions.json")).expect("lose the conditions");
    assert!(matches!(package.next_action(), package::Action::Fault(_)));
}

#[test]
fn a_repair_mark_without_evidence_only_edits_the_condition() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    package
        .apply(StepOutcome::Repaired(Repair {
            files: BTreeMap::from([(
                "drafts/theory.md".to_string(),
                b"# Theory\nFixed.\n".to_vec(),
            )]),
            marks: vec![RepairMark {
                number: 1,
                evidence: "  ".to_string(),
                withdraw: false,
            }],
        }))
        .expect("repair");
    assert_eq!(status(&package, 1), ConditionStatus::Edited);
}

#[test]
fn the_reviewers_latest_job_is_kept_for_the_closure_to_continue() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    common::written(&mut package);
    package
        .apply(StepOutcome::Examined(package::Examination {
            findings: vec![reviewer_finding("Concept 1")],
            reviewer: "P01-v1-0007-review-a1".to_string(),
            ..Default::default()
        }))
        .expect("examine");
    assert_eq!(
        package.reviewer_session().as_deref(),
        Some("P01-v1-0007-review-a1")
    );
    package.apply(StepOutcome::Merged).expect("merge");
    repair_all(&mut package, "# Theory\nFixed.\n");
    package
        .apply(StepOutcome::Closed(Closure {
            verdicts: vec![verdict(1, Verdict::Fixed)],
            reviewer: "P01-v1-0009-close-a1".to_string(),
            ..Closure::default()
        }))
        .expect("close");
    assert_eq!(
        package.reviewer_session().as_deref(),
        Some("P01-v1-0009-close-a1")
    );
}

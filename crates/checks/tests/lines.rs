//! The Lines check, and how run_all reports every check.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use checks::{CheckInputs, run_all};
use course::Course;

fn inputs(theory_lines: usize) -> (testkit::TempDir, CheckInputs) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let mut files = BTreeMap::new();
    files.insert(
        "drafts/theory.md".to_string(),
        "line\n".repeat(theory_lines).into_bytes(),
    );
    files.insert(
        "drafts/practical.md".to_string(),
        "line\n".repeat(30).into_bytes(),
    );
    files.insert(
        "drafts/answers.md".to_string(),
        "line\n".repeat(15).into_bytes(),
    );
    let inputs = CheckInputs::new(&course, files);
    (dir, inputs)
}

#[test]
fn a_document_shorter_than_its_target_is_no_finding() {
    let (_dir, inputs) = inputs(3);
    let report = run_all(&inputs)
        .into_iter()
        .find(|r| r.check == "lines")
        .expect("a lines report");
    assert!(report.passed, "{:?}", report.findings);
}

#[test]
fn lines_check_passes_documents_at_their_targets() {
    let (_dir, inputs) = inputs(30);
    let report = run_all(&inputs)
        .into_iter()
        .find(|r| r.check == "lines")
        .expect("a lines report");
    assert!(report.passed, "{:?}", report.findings);
}

#[test]
fn a_report_names_the_hashes_it_judged() {
    let (_dir, inputs) = inputs(30);
    let report = run_all(&inputs).into_iter().next().expect("one report");
    assert_eq!(report.judged.len(), 3);
    assert_eq!(report.implementation_hash.len(), 64);
    assert_eq!(report.rule_data_hash.len(), 64);
}

#[test]
fn a_panicking_check_becomes_a_failed_report() {
    let (_dir, inputs) = inputs(30);
    let report = checks::run_as("boom", |_| panic!("planted crash"), &inputs);
    assert!(!report.passed);
    assert!(report.findings[0].what.contains("boom check crashed"));
}

#[test]
fn a_document_past_its_target_is_a_finding() {
    let (_dir, inputs) = inputs(31);
    let report = run_all(&inputs)
        .into_iter()
        .find(|r| r.check == "lines")
        .expect("a lines report");
    assert_eq!(report.findings.len(), 1, "{:?}", report.findings);
    assert_eq!(report.findings[0].document, "theory");
    assert!(
        report.findings[0]
            .what
            .contains("31 lines, past its target of 30"),
        "{:?}",
        report.findings
    );
}

#[test]
fn the_target_counts_only_the_week_plans_weekday_study_days() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = course::PackageId::parse(&course, "P01").expect("P01");
    let mut plan = course.week_plan(&id).expect("P01 has a plan").clone();
    let weekdays = plan.days.len();
    for name in ["Sat", "Sun"] {
        let mut day = plan.days[0].clone();
        day.weekday = name.to_string();
        plan.days.push(day);
    }
    let target = u32::try_from(weekdays * 500).expect("a target");
    let inputs = CheckInputs::new(&course, BTreeMap::new()).with_plan(Some(&plan));
    assert_eq!(
        inputs.line_targets.get("theory"),
        Some(&target),
        "weekend days add no lines"
    );
    assert_eq!(inputs.line_targets.get("practical"), Some(&target));
    assert_eq!(
        inputs.line_targets.get("answers"),
        None,
        "the Answers get no target"
    );
}

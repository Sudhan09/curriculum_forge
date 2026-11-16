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
fn lines_check_fails_a_short_document() {
    let (_dir, inputs) = inputs(28);
    let report = run_all(&inputs)
        .into_iter()
        .find(|r| r.check == "lines")
        .expect("a lines report");
    assert!(!report.passed);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].document, "theory");
    assert!(
        report.findings[0]
            .what
            .contains("28 lines; its target is 30, so at least 29")
    );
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
fn a_document_past_105_percent_is_a_finding() {
    let (_dir, inputs) = inputs(32);
    let report = run_all(&inputs)
        .into_iter()
        .find(|r| r.check == "lines")
        .expect("a lines report");
    assert!(
        report.findings[0].what.contains("so at most 31"),
        "{:?}",
        report.findings
    );
}

#[test]
fn the_target_comes_from_the_week_plans_study_days() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = course::PackageId::parse(&course, "P01").expect("P01");
    let plan = course.week_plan(&id);
    let days = plan.expect("P01 has a plan").days.len();
    let weekend = plan
        .expect("a plan")
        .days
        .iter()
        .filter(|d| d.weekday == "Sat" || d.weekday == "Sun")
        .count();
    let target = u32::try_from((days - weekend) * 500 + weekend * 350).expect("a target");
    let inputs = CheckInputs::new(&course, BTreeMap::new()).with_plan(plan);
    assert_eq!(inputs.line_targets.get("theory"), Some(&target));
    assert_eq!(inputs.line_targets.get("practical"), Some(&target));
    assert_eq!(
        inputs.line_targets.get("answers"),
        None,
        "the Answers get no target"
    );
}

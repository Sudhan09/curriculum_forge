//! The No accepted text check: in a proof course every job carries a passing leak scan for its week.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use checks::{CheckFinding, CheckInputs, run_all};
use course::{Course, PackageId};

fn findings(proof: bool, manifests: &[(&str, &str)]) -> Vec<CheckFinding> {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01");
    let mut inputs = CheckInputs::for_package(&course, &id, BTreeMap::new()).with_manifests(
        manifests
            .iter()
            .map(|(job, text)| ((*job).to_string(), text.as_bytes().to_vec()))
            .collect(),
    );
    inputs.proof = proof;
    run_all(&inputs)
        .into_iter()
        .find(|r| r.check == "accepted")
        .expect("an accepted report")
        .findings
}

const SCANNED: &str =
    r#"{"schema": 1, "job_id": "a", "files": [], "leak_scan": {"week": "P01", "sentences": 40}}"#;
const UNSCANNED: &str = r#"{"schema": 1, "job_id": "b", "files": []}"#;
const OTHER_WEEK: &str =
    r#"{"schema": 1, "job_id": "c", "files": [], "leak_scan": {"week": "P02", "sentences": 40}}"#;

#[test]
fn a_proof_job_without_its_weeks_scan_is_a_finding() {
    let found = findings(
        true,
        &[
            ("P01-v1-0001-write-code-a1", SCANNED),
            ("P01-v1-0002-write-theory-a1", UNSCANNED),
            ("P01-v1-0003-review-a1", OTHER_WEEK),
        ],
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0]
            .what
            .contains("P01-v1-0002-write-theory-a1, P01-v1-0003-review-a1"),
        "{found:?}"
    );
    assert!(!found[0].what.contains("0001"));
}

#[test]
fn a_course_with_no_accepted_weeks_needs_no_scan() {
    assert_eq!(
        findings(false, &[("P01-v1-0002-write-theory-a1", UNSCANNED)]),
        []
    );
}

//! A check judges only with a current record that beats Sol; until then it is shadow and the Reviewer judges its rule.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use checks::{CheckInputs, CheckRecord, Mode, list, run_all, shadow_rules};
use course::Course;

fn judging(
    texts: u32,
    check_right: u32,
    sol_right: u32,
    check_ms: u64,
    sol_ms: u64,
) -> CheckRecord {
    CheckRecord {
        check: "lines".to_string(),
        mode: Mode::Judging,
        implementation_hash: "h".to_string(),
        texts,
        check_right,
        sol_right,
        check_ms,
        sol_ms,
        sol_model: "gpt-6.1-sol".to_string(),
        sol_effort: "xhigh".to_string(),
        date: "2026-11-16".to_string(),
        evidence_hash: "e".to_string(),
    }
}

#[test]
fn a_record_judges_only_when_it_beats_sol_on_the_current_code() {
    assert!(judging(10, 10, 9, 5, 9_000).beats_sol("h"));
    assert!(
        !judging(9, 9, 8, 5, 9_000).beats_sol("h"),
        "fewer than 10 texts"
    );
    assert!(
        !judging(10, 9, 9, 5, 9_000).beats_sol("h"),
        "right as often as Sol"
    );
    assert!(
        !judging(10, 10, 9, 9_000, 9_000).beats_sol("h"),
        "no faster"
    );
    assert!(
        !judging(10, 10, 9, 5, 9_000).beats_sol("other"),
        "made on older code"
    );
    let other = CheckRecord {
        sol_model: "gpt-5".to_string(),
        ..judging(10, 10, 9, 5, 9_000)
    };
    assert!(!other.beats_sol("h"), "beaten by a judge that isn't Sol");
    let lower = CheckRecord {
        sol_effort: "low".to_string(),
        ..judging(10, 10, 9, 5, 9_000)
    };
    assert!(!lower.beats_sol("h"), "beaten by Sol at a lower effort");
    let shadow = CheckRecord {
        mode: Mode::Shadow,
        ..judging(10, 10, 9, 5, 9_000)
    };
    assert!(!shadow.beats_sol("h"), "a shadow record never judges");
}

#[test]
fn an_uncalibrated_check_is_shadow_and_its_rule_goes_to_the_reviewer() {
    let records = list();
    let lines = records
        .iter()
        .find(|r| r.check == "lines")
        .expect("lines has a record");
    assert_eq!(lines.mode, Mode::Shadow);
    let rules = shadow_rules();
    let rule = rules
        .iter()
        .find(|r| r.check == "lines")
        .expect("lines' rule");
    assert!(rule.rule.contains("500 lines a study day"), "{}", rule.rule);
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let reports = run_all(&CheckInputs::new(&course, BTreeMap::new()));
    let hashes = checks::implementation_hashes();
    for report in &reports {
        let record = records
            .iter()
            .find(|r| r.check == report.check)
            .expect("every check has a record");
        let mode = if record.beats_sol(&hashes[&report.check]) {
            Mode::Judging
        } else {
            Mode::Shadow
        };
        assert_eq!(report.mode, mode, "{}", report.check);
        if record.texts == 0 {
            assert_eq!(report.mode, Mode::Shadow, "{}", report.check);
        }
    }
}

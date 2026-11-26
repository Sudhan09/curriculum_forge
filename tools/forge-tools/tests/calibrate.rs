//! Calibration: one judge job per hand-marked text, and scores that let a check judge only when it beats Sol.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;
use std::path::Path;

use checks::{CheckRecord, Mode};
use course::Course;
use forge_tools::calibrate::{prepare, score, sha256};
use serde_json::json;

/// A private folder with ten texts marked for Banned content: five with an em dash, five without.
fn private_folder(sol_right: usize, sol_ms_each: u64) -> testkit::TempDir {
    let dir = testkit::TempDir::new("calibrate").expect("a temporary folder");
    let texts = dir.path().join("calibration/texts");
    let replies = dir.path().join("calibration/replies");
    fs::create_dir_all(&texts).expect("texts");
    fs::create_dir_all(&replies).expect("replies");
    let mut marks = Vec::new();
    for n in 0..10 {
        let breaks = n % 2 == 0;
        let ending = if breaks {
            " \u{2014} always"
        } else {
            ", always"
        };
        let theory = format!("# Theory\n\n### Concept 1 - Sets\n\nA set keeps one copy{ending}.\n");
        let text = json!({
            "schema": 1,
            "source": format!("planted {n}"),
            "documents": {"theory": theory},
            "marks": {"banned": breaks}
        });
        fs::write(texts.join(format!("t{n:02}.json")), text.to_string()).expect("a text");
        marks.push(breaks);
    }
    let course_dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(course_dir.path()).expect("the fixture course loads");
    prepare(dir.path(), &course).expect("prepared");
    for (n, breaks) in marks.into_iter().enumerate() {
        let job =
            fs::read(dir.path().join(format!("calibration/jobs/t{n:02}.json"))).expect("a job");
        let sol = if n < sol_right { breaks } else { !breaks };
        let reply = json!({
            "model": "gpt-6.1-sol",
            "effort": "xhigh",
            "job_hash": sha256(&job),
            "started_ms": 1_000_000 + n as u64 * 10_000,
            "finished_ms": 1_000_000 + n as u64 * 10_000 + sol_ms_each,
            "reply": {"verdicts": {"banned": sol}}
        });
        fs::write(replies.join(format!("t{n:02}.json")), reply.to_string()).expect("a reply");
    }
    dir
}

/// Scores the folder against the fixture course into a fresh modes file, and returns Banned content's record.
fn banned_record(private: &Path) -> (CheckRecord, Vec<CheckRecord>) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let modes = private.join("modes.json");
    fs::write(&modes, include_str!("../../../crates/checks/modes.json")).expect("modes");
    let records = score(private, &course, &modes, "2026-11-16").expect("scored");
    let text = fs::read_to_string(&modes).expect("read modes");
    assert!(
        text.starts_with("{\n  \"schema\": 1,\n  \"records\": [\n    {\n      \"check\": \"accepted\",\n      \"mode\""),
        "modes.json keeps the record's field order: {text}"
    );
    let written: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(
        written["records"].as_array().map(Vec::len),
        Some(records.len())
    );
    let banned = records
        .iter()
        .find(|r| r.check == "banned")
        .expect("a banned record")
        .clone();
    (banned, records)
}

#[test]
fn a_check_that_ties_sol_stays_shadow() {
    let private = private_folder(10, 1_000);
    let (banned, _) = banned_record(private.path());
    assert_eq!(
        (banned.texts, banned.check_right, banned.sol_right),
        (10, 10, 10)
    );
    assert_eq!(banned.sol_ms, 10_000);
    assert_eq!(banned.mode, Mode::Shadow);
    assert_eq!(banned.sol_model, "gpt-6.1-sol");
    assert_eq!(banned.date, "2026-11-16");
}

#[test]
fn a_check_that_beats_sol_on_both_judges() {
    let private = private_folder(9, 1_000);
    let (banned, records) = banned_record(private.path());
    assert_eq!((banned.check_right, banned.sol_right), (10, 9));
    assert!(banned.check_ms < banned.sol_ms, "{banned:?}");
    assert_eq!(banned.mode, Mode::Judging);
    assert_eq!(banned.implementation_hash.len(), 64);
    assert_eq!(banned.evidence_hash.len(), 64);
    let lines = records.iter().find(|r| r.check == "lines").expect("lines");
    assert_eq!((lines.mode, lines.texts), (Mode::Shadow, 0));
    let names: Vec<&str> = records.iter().map(|r| r.check.as_str()).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted);
}

#[test]
fn a_check_slower_than_sol_stays_shadow() {
    let private = private_folder(9, 0);
    let (banned, _) = banned_record(private.path());
    assert_eq!(banned.sol_ms, 0);
    assert_eq!(banned.mode, Mode::Shadow);
}

#[test]
fn prepare_writes_one_job_per_text_and_score_needs_every_reply() {
    let private = private_folder(10, 1_000);
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    assert_eq!(prepare(private.path(), &course).expect("prepared"), 10);
    let job: serde_json::Value = serde_json::from_slice(
        &fs::read(private.path().join("calibration/jobs/t00.json")).expect("a job"),
    )
    .expect("JSON");
    let brief = job["brief"].as_str().expect("a brief");
    assert!(brief.contains("- banned: No time estimates"), "{brief}");
    assert!(
        brief.contains("- words: A sentence has at most 20 words"),
        "{brief}"
    );
    assert!(
        brief.contains("A set keeps one copy \u{2014} always."),
        "{brief}"
    );
    let required = &job["reply_schema"]["properties"]["verdicts"]["required"];
    assert!(
        required
            .as_array()
            .is_some_and(|names| names.iter().any(|n| n == "banned")),
        "{required}"
    );
    fs::remove_file(private.path().join("calibration/replies/t03.json")).expect("drop a reply");
    let modes = private.path().join("modes.json");
    let failed =
        score(private.path(), &course, &modes, "2026-11-16").expect_err("a reply is missing");
    assert!(failed.to_string().contains("t03.json"), "{failed}");
}

/// Scores the folder against a fresh fixture course, expecting a refusal, and returns its message.
fn refusal(private: &Path) -> String {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let modes = private.join("modes.json");
    score(private, &course, &modes, "2026-11-16")
        .expect_err("refused")
        .to_string()
}

#[test]
fn a_reply_from_another_judge_is_refused() {
    for (field, value) in [("model", "gpt-5"), ("effort", "low")] {
        let private = private_folder(9, 1_000);
        let path = private.path().join("calibration/replies/t04.json");
        let mut reply: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).expect("a reply")).expect("JSON");
        reply[field] = value.into();
        fs::write(&path, reply.to_string()).expect("write");
        let failed = refusal(private.path());
        assert!(
            failed.contains("the judge must be gpt-6.1-sol at xhigh"),
            "{failed}"
        );
    }
}

#[test]
fn a_reply_to_a_job_the_text_no_longer_makes_is_refused() {
    let private = private_folder(9, 1_000);
    let path = private.path().join("calibration/texts/t02.json");
    let text = fs::read_to_string(&path).expect("a text");
    fs::write(&path, text.replace("one copy", "a single copy")).expect("write");
    let failed = refusal(private.path());
    assert!(failed.contains("t02.json"), "{failed}");
    assert!(failed.contains("answers another job"), "{failed}");
}

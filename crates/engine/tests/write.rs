//! The Write step: each writer is resumed with its checks' failures, and a bad recording sends the code back.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::sync::atomic::AtomicU32;

use engine::Outcome;
use package::{Action, ConditionStatus, Package, Recordings, SessionOutcome, StepOutcome};
use serde_json::{Value, json};
use testkit::FakeLab;

mod watch;

use watch::{Fixture, Posted, fixture, run};

/// A blank Theory, which the page check, always judging, fails.
fn blank_theory() -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([("drafts/theory.md".to_string(), b"  \n".to_vec())])
}

fn hand_in_theory(f: &Fixture, files: BTreeMap<String, Vec<u8>>) {
    f.desk.desk.then(
        "write-theory",
        json!({"files": ["drafts/theory.md"]}),
        files,
    );
}

fn jobs(f: &Fixture, role: &str) -> Vec<Posted> {
    f.desk
        .seen
        .lock()
        .expect("the watch list")
        .iter()
        .filter(|p| p.ticket.role == role)
        .cloned()
        .collect()
}

fn conditions(f: &Fixture) -> Vec<package::Condition> {
    Package::open(&f.course, &f.id)
        .expect("open P01")
        .conditions()
}

#[test]
fn a_writer_is_resumed_with_check_failures_at_most_twice() {
    let f = fixture();
    for _ in 0..3 {
        hand_in_theory(&f, blank_theory());
    }
    let (_, clean) = testkit::canned("write-theory");
    f.desk.desk.then(
        "repair",
        json!({"files": ["drafts/theory.md"], "marks": [{"number": 1, "evidence": "wrote it"}]}),
        clean,
    );
    assert_eq!(run(&f, FakeLab::default()), Outcome::Delivered(1));
    let theory_jobs = jobs(&f, "write-theory");
    assert_eq!(theory_jobs.len(), 3, "the hand-in and two resumes");
    assert_eq!(theory_jobs[0].ticket.continue_helper, None);
    for pair in theory_jobs.windows(2) {
        assert_eq!(
            pair[1].ticket.continue_helper.as_deref(),
            Some(pair[0].ticket.job_id.as_str()),
            "a resume continues the helper before it"
        );
        assert_ne!(pair[1].ticket.job_id, pair[0].ticket.job_id);
    }
    assert!(!theory_jobs[0].inputs.contains_key("failures.json"));
    for resumed in &theory_jobs[1..] {
        let failures: Value =
            serde_json::from_str(&resumed.inputs["failures.json"]).expect("failures JSON");
        let failures = failures.as_array().expect("a list of failures");
        assert!(
            failures
                .iter()
                .all(|f| f["check"] == "page" && f["document"] == "theory"),
            "only judging checks' failures on this document: {failures:?}"
        );
        assert!(!failures.is_empty());
        assert_eq!(
            resumed.inputs["drafts/theory.md"], "  \n",
            "the draft it handed in"
        );
    }
    let all = conditions(&f);
    let blank = all
        .iter()
        .find(|c| c.finding.source == "page" && c.finding.document == "theory")
        .expect("what still failed became a condition at Examine");
    assert_eq!(blank.status, ConditionStatus::Closed);
    assert_eq!(
        jobs(&f, "write-practical").len(),
        1,
        "a clean hand-in isn't resumed"
    );
}

#[test]
fn a_resume_that_passes_its_checks_ends_the_writing() {
    let f = fixture();
    hand_in_theory(&f, blank_theory());
    let (_, clean) = testkit::canned("write-theory");
    hand_in_theory(&f, clean);
    assert_eq!(run(&f, FakeLab::default()), Outcome::Delivered(1));
    assert_eq!(jobs(&f, "write-theory").len(), 2);
    assert!(conditions(&f).is_empty(), "nothing failed at Examine");
}

#[test]
fn a_bad_recording_sends_the_code_back_to_its_writer() {
    let f = fixture();
    let lab = FakeLab {
        silent: AtomicU32::new(2),
        ..FakeLab::default()
    };
    assert_eq!(run(&f, lab), Outcome::Delivered(1));
    let code_jobs = jobs(&f, "write-code");
    assert_eq!(code_jobs.len(), 2, "the code went back once");
    assert!(!code_jobs[0].inputs.contains_key("failures.json"));
    let again = &code_jobs[1].inputs;
    assert!(
        again.keys().any(|path| path.starts_with("code/")),
        "the code it wrote"
    );
    assert!(
        again["failures.json"].contains("the recorder left no steps"),
        "{}",
        again["failures.json"]
    );
}

#[test]
fn code_whose_run_changes_goes_back_to_its_writer() {
    let f = fixture();
    let lab = FakeLab::default();
    lab.outputs
        .lock()
        .expect("outputs")
        .extend(["6\n".to_string(), "7\n".to_string()]);
    assert_eq!(run(&f, lab), Outcome::Delivered(1));
    let code_jobs = jobs(&f, "write-code");
    assert_eq!(code_jobs.len(), 2, "the code went back once");
    let failures = &code_jobs[1].inputs["failures.json"];
    assert!(failures.contains("a second time"), "{failures}");
    assert!(failures.contains("fake clock"), "{failures}");
    let theory_jobs = jobs(&f, "write-theory");
    assert!(
        theory_jobs[0].ticket.posted_unix >= code_jobs[1].ticket.posted_unix,
        "no document is written from code that can't replay"
    );
}

#[test]
fn a_writer_draft_is_kept_when_its_checks_cannot_run() {
    let f = fixture();
    let mut package = Package::open(&f.course, &f.id).expect("open P01");
    package
        .apply(StepOutcome::Planned {
            brief: b"{}".to_vec(),
        })
        .expect("plan");
    let (_, code) = testkit::canned("write-code");
    package
        .apply(StepOutcome::Session(SessionOutcome { files: code }))
        .expect("the code");
    package
        .apply(StepOutcome::Recorded(Recordings {
            runs: BTreeMap::from([("a".repeat(64), br#"{"exit_code": 0}"#.to_vec())]),
        }))
        .expect("a run");
    assert_eq!(package.next_action(), Action::WriteDocument("theory"));
    drop(package);
    let lab = FakeLab {
        silent: AtomicU32::new(2),
        ..FakeLab::default()
    };
    let _ended = run(&f, lab);
    let seen: Vec<Posted> = f.desk.seen.lock().expect("the watch list").clone();
    let review = seen
        .iter()
        .position(|p| p.ticket.role == "review")
        .expect("Examine ran");
    let before = seen[..review]
        .iter()
        .filter(|p| p.ticket.role == "write-theory")
        .count();
    assert_eq!(before, 1, "the hand-in wasn't lost and asked for again");
    let (_, canned) = testkit::canned("write-theory");
    let theory = String::from_utf8(canned["drafts/theory.md"].clone()).expect("UTF-8");
    assert_eq!(
        seen[review].inputs["drafts/theory.md"], theory,
        "the hand-in was kept for Examine to judge"
    );
}

#[test]
fn the_frozen_brief_gives_writers_the_week_plan() {
    let f = fixture();
    assert_eq!(run(&f, FakeLab::default()), Outcome::Delivered(1));
    for role in [
        "write-code",
        "write-theory",
        "write-practical",
        "write-answers",
        "review",
    ] {
        let job = &jobs(&f, role)[0];
        let brief: Value = serde_json::from_str(&job.inputs["brief.json"]).expect("brief JSON");
        let plan = &brief["week_plan"];
        for list in [
            "concepts",
            "builds",
            "bugs",
            "measured",
            "defense_questions",
            "contracts",
        ] {
            assert!(
                plan[list].as_array().is_some_and(|l| !l.is_empty()),
                "{role} gets the plan's {list}"
            );
        }
        assert!(plan["checkpoint"]["criteria"].is_array(), "{role}");
        assert!(plan.get("bands").is_none(), "line bands hold a floor");
        assert!(brief["line_targets"]["theory"].is_u64());
        assert!(brief["line_targets"].get("answers").is_none());
    }
    let review = &jobs(&f, "review")[0];
    let context: Value =
        serde_json::from_str(&review.inputs["check-context.json"]).expect("context JSON");
    assert!(context.get("week_plan").is_none(), "the plan is read once");
    assert!(context["tone_lint"].is_array());
    let answers = &jobs(&f, "write-answers")[0].brief;
    assert!(
        !answers.contains("answers document has at most"),
        "{answers}"
    );
    assert!(answers.contains("The answers document has no line limit"));
    assert!(
        answers.contains("A sentence has at most"),
        "word limits stay"
    );
    let theory = &jobs(&f, "write-theory")[0].brief;
    assert!(theory.contains("The theory document has at most"));
    assert!(!theory.contains("answers document"), "only its own limit");
}

#[test]
fn a_writer_is_told_the_rules_its_work_is_held_to() {
    let f = fixture();
    assert_eq!(run(&f, FakeLab::default()), Outcome::Delivered(1));
    for role in ["write-theory", "write-practical", "write-answers", "coach"] {
        let brief = &jobs(&f, role)[0].brief;
        assert!(
            brief.contains("## The rules your work is held to"),
            "{role}"
        );
        for (name, rule) in checks::rules() {
            let listed = brief.contains(&format!("- {name}: {rule}"));
            assert_eq!(listed, name != "accepted", "{role} and the {name} rule");
        }
        assert!(
            !brief.contains("Judge each of these"),
            "{role} judges nothing"
        );
        assert!(brief.contains("- Count once:"), "{role}");
        assert!(brief.contains("runs with python3"), "{role}");
    }
    let code = &jobs(&f, "write-code")[0].brief;
    assert!(
        !code.contains("rules your work is held to"),
        "document rules"
    );
    let review = &jobs(&f, "review")[0].brief;
    assert!(review.contains("## Rules the checks don't judge yet"));
    assert!(!review.contains("rules your work is held to"));
    assert!(!review.contains("- Count once:"));
}

#[test]
fn the_practical_writer_gets_the_whole_practical_template() {
    let f = fixture();
    assert_eq!(run(&f, FakeLab::default()), Outcome::Delivered(1));
    let whole = f.course.template("build-ship").expect("Build & Ship");
    let practical = &jobs(&f, "write-practical")[0];
    assert_eq!(practical.inputs["build-ship.md"], whole);
    assert_ne!(practical.inputs["template.md"], whole, "Round 1's part");
    assert!(practical.brief.contains("`inputs/build-ship.md`"));
    for role in ["write-theory", "write-answers"] {
        assert!(!jobs(&f, role)[0].inputs.contains_key("build-ship.md"));
    }
    let review = &jobs(&f, "review")[0];
    assert_eq!(review.inputs["templates/build-ship.md"], whole);
    let theory = &jobs(&f, "write-theory")[0].brief;
    for heading in ["## Why this week", "## Put it together", "## Self-test"] {
        assert!(theory.contains(heading), "the Theory brief names {heading}");
    }
    assert!(theory.contains("a few concepts at a time"));
    let answers = &jobs(&f, "write-answers")[0].brief;
    assert!(answers.contains("`## Gauntlet debriefs`"));
    assert!(!theory.contains("few steps"), "no pressure to write less");
}

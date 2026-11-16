//! The Coach: one session per version after the documents and before Examine, judged like any draft.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use engine::Outcome;
use serde_json::{Value, json};
use testkit::FakeLab;

mod watch;

use watch::{Posted, fixture, run};

#[test]
fn the_coach_runs_once_per_version_before_examine() {
    let f = fixture();
    let (_, canned) = testkit::canned("write-theory");
    let mut tailored = canned["drafts/theory.md"].clone();
    tailored.extend_from_slice(b"\n");
    f.desk.desk.then(
        "coach",
        json!({"files": ["drafts/theory.md", "drafts/extra.md"]}),
        BTreeMap::from([
            ("drafts/theory.md".to_string(), tailored.clone()),
            ("drafts/extra.md".to_string(), b"# Extra\n".to_vec()),
        ]),
    );
    assert_eq!(run(&f, FakeLab::default()), Outcome::Delivered(1));
    let seen: Vec<Posted> = f.desk.seen.lock().expect("the watch list").clone();
    let at = |role: &str| -> Vec<usize> {
        seen.iter()
            .enumerate()
            .filter(|(_, p)| p.ticket.role == role)
            .map(|(n, _)| n)
            .collect()
    };
    let coach = at("coach");
    assert_eq!(coach.len(), 1, "one Coach session for the version");
    assert!(at("write-answers").iter().all(|n| *n < coach[0]));
    let review = at("review");
    assert!(review.iter().all(|n| *n > coach[0]), "Examine follows");
    let job = &seen[coach[0]];
    let profile: Value = serde_json::from_str(&job.inputs["profile.json"]).expect("JSON");
    assert_eq!(profile["hours_per_week"], 10);
    assert!(profile["computer"]["memory_gb"].is_u64(), "{profile}");
    assert!(profile["study_days"].is_array(), "{profile}");
    for input in [
        "drafts/theory.md",
        "drafts/practical.md",
        "drafts/answers.md",
        "tone.md",
    ] {
        assert!(job.inputs.contains_key(input), "{input}");
    }
    let reviewed = &seen[review[0]];
    assert_eq!(
        reviewed.inputs["drafts/theory.md"].as_bytes(),
        tailored.as_slice(),
        "the Reviewer judges the tailored draft"
    );
    assert!(!reviewed.inputs.contains_key("drafts/extra.md"));
}

//! Repair and closure: the closure continues the Reviewer that found the conditions, and every closure gets them frozen.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use engine::Outcome;
use package::Package;
use serde_json::{Value, json};
use testkit::FakeLab;

mod watch;

use watch::{Fixture, Posted, fixture, run};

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

fn repair(f: &Fixture, text: &str) {
    f.desk.desk.then(
        "repair",
        json!({"files": ["drafts/theory.md"], "marks": [{"number": 1, "evidence": "rewrote the sum"}]}),
        BTreeMap::from([("drafts/theory.md".to_string(), text.as_bytes().to_vec())]),
    );
}

fn close(f: &Fixture, verdict: &str) {
    f.desk.desk.then(
        "close",
        json!({"files": [], "verdicts": [{"number": 1, "verdict": verdict, "evidence": "line 3"}], "findings": []}),
        BTreeMap::new(),
    );
}

#[test]
fn closure_continues_the_same_reviewer_helper_or_gives_a_fresh_one_the_frozen_findings() {
    let f = fixture();
    f.desk.desk.then(
        "review",
        json!({"files": [], "findings": [{"document": "theory", "section": "Concept 1", "rule": "correctness",
            "what": "the sum is wrong", "fix": "fix the sum", "evidence": "line 3"}]}),
        BTreeMap::new(),
    );
    repair(&f, "# Theory\nA first try.\n");
    close(&f, "still_open");
    repair(
        &f,
        "# Theory\nThe right sum.\n\n```python\nprint(double(4))\n```\n",
    );
    close(&f, "fixed");
    assert_eq!(run(&f, FakeLab::default()), Outcome::Delivered(1));
    let review = &jobs(&f, "review")[0];
    let closes = jobs(&f, "close");
    assert_eq!(closes.len(), 2);
    assert_eq!(
        closes[0].ticket.continue_helper.as_deref(),
        Some(review.ticket.job_id.as_str()),
        "the first closure continues the Reviewer that found the condition"
    );
    assert_eq!(
        closes[1].ticket.continue_helper.as_deref(),
        Some(closes[0].ticket.job_id.as_str()),
        "the next closure continues the same helper again"
    );
    for closure in &closes {
        let conditions: Value =
            serde_json::from_str(&closure.inputs["conditions.json"]).expect("JSON");
        assert_eq!(
            conditions[0]["finding"]["what"], "the sum is wrong",
            "a fresh Reviewer gets the frozen finding"
        );
        for input in [
            "brief.json",
            "tone.md",
            "check-context.json",
            "templates/theory.md",
            "templates/practical.md",
            "templates/answers.md",
        ] {
            assert!(
                closure.inputs.contains_key(input),
                "a regression is judged by {input}"
            );
        }
        for rule in checks::shadow_rules() {
            assert!(
                closure
                    .brief
                    .contains(&format!("- {}: {}", rule.check, rule.rule)),
                "{} is missing from the closure's brief",
                rule.check
            );
        }
    }
    let package = Package::open(&f.course, &f.id).expect("open P01");
    let last = closes.last().expect("a closure");
    assert_eq!(
        last.inputs.get(package::REPORT).map(String::as_bytes),
        package.read(package::REPORT).as_deref(),
        "the closure judged against the replay its own Close step made"
    );
    assert!(
        !closes[0].inputs[package::REPORT].contains("double(4)"),
        "the first repair added no sample"
    );
    assert!(
        closes[1].inputs[package::REPORT].contains("double(4)"),
        "the second closure sees the sample its repair added, as the lab ran it"
    );
    for repair in jobs(&f, "repair") {
        for input in [
            "replay/report.json",
            "tone.md",
            "brief.json",
            "drafts/theory.md",
        ] {
            assert!(repair.inputs.contains_key(input), "{input}");
        }
    }
}

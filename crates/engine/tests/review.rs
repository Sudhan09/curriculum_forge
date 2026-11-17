//! The Reviewer's full review: one fresh session with every shadow rule and what it needs to judge each area.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;

use course::{Course, PackageId};
use package::Package;
use serde_json::{Value, json};
use testkit::{FakeLab, TempDir};

mod watch;

use watch::{Fixture, Posted, Watching, run};

/// The fixture course with P01 and P02, P01's Theory in the prior folder, and P02 asked for.
fn second_week() -> Fixture {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let curriculum = dir.path().join("design/curriculum");
    let mut plan: Value =
        serde_json::from_str(&fs::read_to_string(curriculum.join("P01.json")).expect("P01"))
            .expect("JSON");
    plan["id"] = "P02".into();
    plan["calendar"] = 2.into();
    fs::write(curriculum.join("P02.json"), plan.to_string()).expect("a plan");
    let list = json!({"schema": 1, "packages": [
        {"id": "P01", "title": "One"}, {"id": "P02", "title": "Two"}
    ]});
    fs::write(curriculum.join("curriculum.json"), list.to_string()).expect("the curriculum");
    let prior = dir.path().join("design/prior/P01");
    fs::create_dir_all(&prior).expect("the prior folder");
    fs::write(
        prior.join("theory.md"),
        "# P01 Theory\n\n### Concept 1 - Sets\n\nA set.\n",
    )
    .expect("P01's Theory");
    let course = Course::open(dir.path()).expect("the course loads");
    let id = PackageId::parse(&course, "P02").expect("P02");
    Package::open(&course, &id)
        .expect("open P02")
        .request()
        .expect("the learner asks");
    Fixture {
        _dir: dir,
        desk_dir: TempDir::new("desk").expect("a desk folder"),
        course,
        id,
        desk: Watching::default(),
    }
}

fn review_job(f: &Fixture) -> Posted {
    f.desk
        .seen
        .lock()
        .expect("the watch list")
        .iter()
        .find(|p| p.ticket.role == "review")
        .cloned()
        .expect("a review job")
}

#[test]
fn shadow_rules_reach_the_reviewers_brief() {
    let f = second_week();
    let _ended = run(&f, FakeLab::default());
    let review = review_job(&f);
    let shadow = checks::shadow_rules();
    assert!(!shadow.is_empty());
    for rule in &shadow {
        assert!(
            review
                .brief
                .contains(&format!("- {}: {}", rule.check, rule.rule)),
            "{} is missing:\n{}",
            rule.check,
            review.brief
        );
    }
    for (name, _) in checks::rules() {
        if !shadow.iter().any(|r| r.check == name) {
            assert!(
                !review.brief.contains(&format!("- {name}: ")),
                "{name} judges, so its rule stays with the check"
            );
        }
    }
    assert_eq!(review.ticket.continue_helper, None, "a fresh session");
}

#[test]
fn the_reviewer_gets_the_failed_shadow_checks_as_leads() {
    let f = second_week();
    let _ended = run(&f, FakeLab::default());
    let review = review_job(&f);
    let leads: Vec<Value> =
        serde_json::from_str(review.inputs.get("leads.json").expect("leads.json")).expect("JSON");
    assert!(
        !leads.is_empty(),
        "the fixture's drafts fail a shadow check"
    );
    let shadow = checks::shadow_rules();
    for lead in &leads {
        let check = lead["check"].as_str().expect("a check");
        assert!(shadow.iter().any(|r| r.check == check), "{check} judges");
        assert!(lead["what"].as_str().is_some_and(|w| !w.is_empty()));
    }
    assert!(review.brief.contains("inputs/leads.json"));
}

#[test]
fn the_reviewer_gets_the_plan_the_tone_the_checks_context_and_last_week() {
    let f = second_week();
    let _ended = run(&f, FakeLab::default());
    let review = review_job(&f);
    for input in [
        "brief.json",
        "tone.md",
        "check-context.json",
        "replay/report.json",
        "drafts/theory.md",
        "code/double.py",
        "templates/theory.md",
        "templates/practical.md",
        "templates/answers.md",
    ] {
        assert!(
            review.inputs.contains_key(input),
            "{input} in {:?}",
            review.inputs.keys()
        );
    }
    let context: Value = serde_json::from_str(&review.inputs["check-context.json"]).expect("JSON");
    let brief: Value = serde_json::from_str(&review.inputs["brief.json"]).expect("JSON");
    assert_eq!(brief["week_plan"]["id"], "P02", "the plan the writers got");
    assert!(context.get("week_plan").is_none(), "the plan is read once");
    assert!(
        context["earlier_documents_headings"]["p01_theory"].is_array(),
        "{context}"
    );
    assert_eq!(
        review.inputs["previous/theory.md"],
        "# P01 Theory\n\n### Concept 1 - Sets\n\nA set.\n"
    );
}

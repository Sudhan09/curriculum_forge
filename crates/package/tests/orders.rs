//! Orders cap rounds, tries and sessions; an ended order is planned again for its named parts, three at most.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

mod common;

use std::collections::BTreeMap;

use common::{merged, open, repair_all, reviewer_finding, session, verdict};
use package::{
    Action, Closure, ConditionStatus, MAX_ROUNDS, Package, Phase, Recordings, StepOutcome, Verdict,
};

fn plan(package: &mut Package) {
    package
        .apply(StepOutcome::Planned {
            brief: b"{}".to_vec(),
        })
        .expect("plan");
}

fn record(package: &mut Package, exit_code: i32) {
    let run = format!("{{\"exit_code\": {exit_code}}}");
    package
        .apply(StepOutcome::Recorded(Recordings {
            runs: BTreeMap::from([("a".repeat(64), run.into_bytes())]),
        }))
        .expect("record");
}

fn still_open(package: &mut Package) {
    repair_all(
        package,
        &format!("# theory\ntry {}\n", package.state().step),
    );
    package
        .apply(StepOutcome::Closed(Closure {
            verdicts: vec![verdict(1, Verdict::StillOpen)],
            ..Closure::default()
        }))
        .expect("close");
}

/// Merges one Reviewer condition on the theory and keeps it open until the order ends.
fn end_an_order(package: &mut Package) {
    merged(package, &[], vec![reviewer_finding("Concept 1")]);
    for _ in 0..3 {
        still_open(package);
    }
}

#[test]
fn a_condition_open_after_its_third_try_ends_the_order() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    still_open(&mut package);
    still_open(&mut package);
    assert_eq!(package.next_action(), Action::Repair);
    still_open(&mut package);
    let c1 = &package.conditions()[0];
    assert_eq!(c1.status, ConditionStatus::Rewrite);
    assert_eq!(c1.tries, 3);
    assert_eq!(
        package.next_action(),
        Action::Plan,
        "the next order plans again"
    );
    assert_eq!(package.order().number, 1);
}

#[test]
fn round_twelve_ends_the_order() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    for round in 1..MAX_ROUNDS {
        repair_all(&mut package, "# theory\n");
        assert_eq!(package.order().rounds, round);
        assert_eq!(package.next_action(), Action::Repair, "round {round}");
    }
    repair_all(&mut package, "# theory\n");
    assert_eq!(package.conditions()[0].status, ConditionStatus::Rewrite);
    assert_eq!(package.next_action(), Action::Plan);
}

#[test]
fn code_failing_after_three_sessions_ends_the_order() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    plan(&mut package);
    for try_number in 1..=3 {
        assert_eq!(
            package.next_action(),
            Action::WriteCode,
            "session {try_number}"
        );
        package
            .apply(StepOutcome::Session(session(&[(
                "code/double.py",
                &format!("raise SystemExit({try_number})\n"),
            )])))
            .expect("code");
        assert_eq!(package.next_action(), Action::Record);
        record(&mut package, 1);
    }
    assert_eq!(package.next_action(), Action::Plan);
    plan(&mut package);
    assert_eq!(package.order().number, 2);
    assert_eq!(
        package.next_action(),
        Action::WriteCode,
        "the next order writes the code from scratch"
    );
}

#[test]
fn a_document_session_without_its_document_counts_as_used() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    plan(&mut package);
    package
        .apply(StepOutcome::Session(session(&[(
            "code/double.py",
            "print(6)\n",
        )])))
        .expect("code");
    record(&mut package, 0);
    for _ in 0..3 {
        assert_eq!(package.next_action(), Action::WriteDocument("theory"));
        package
            .apply(StepOutcome::Session(session(&[])))
            .expect("an empty session applies");
    }
    assert_eq!(package.next_action(), Action::Plan);
}

#[test]
fn the_next_order_rewrites_only_the_named_parts() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    end_an_order(&mut package);
    plan(&mut package);
    assert_eq!(package.order().number, 2);
    assert_eq!(package.order().rounds, 0);
    let index = &package.state().index;
    for kept in ["drafts/practical.md", "drafts/answers.md", "code/double.py"] {
        assert!(index.contains_key(kept), "{kept} stays");
    }
    for gone in [
        "drafts/theory.md",
        "conditions.json",
        "examination.json",
        "review/findings.json",
    ] {
        assert!(!index.contains_key(gone), "{gone} goes");
    }
    assert!(index.keys().all(|k| !k.starts_with("closure/")));
    assert!(package.read("orders/1/conditions.json").is_some());
    assert_eq!(package.next_action(), Action::WriteDocument("theory"));
}

#[test]
fn a_third_order_ending_open_is_an_engine_fault() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    end_an_order(&mut package);
    for order in 2..=3 {
        plan(&mut package);
        assert_eq!(package.order().number, order);
        end_an_order(&mut package);
    }
    let action = package.next_action();
    assert!(matches!(action, Action::Fault(_)), "{action:?}");
    package.apply(StepOutcome::Faulted).expect("pause");
    assert_eq!(package.status().phase, Phase::Paused);
    assert_eq!(package.next_action(), Action::Paused);
}

#[test]
fn the_measure_falls_and_never_goes_below_zero() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    merged(&mut package, &[], vec![reviewer_finding("Concept 1")]);
    let before = package.measure();
    still_open(&mut package);
    let after = package.measure();
    assert!(after.rounds_left < before.rounds_left);
    assert!(after.tries_left < before.tries_left);
    for _ in 0..MAX_ROUNDS {
        if package.next_action() != Action::Repair {
            break;
        }
        let same = package.read("drafts/theory.md").expect("the theory");
        repair_all(&mut package, &String::from_utf8(same).expect("UTF-8"));
    }
    let spent = package.measure();
    assert_eq!(spent.rounds_left, 0);
    assert_eq!(
        spent.tries_left, 0,
        "a condition in Rewrite no longer counts"
    );
}

#[test]
fn the_stuck_parts_carry_the_conditions_that_ended_the_order() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    assert_eq!(package.stuck_parts(), None, "no order ended");
    end_an_order(&mut package);
    let stuck = package.stuck_parts().expect("the order ended");
    assert_eq!(stuck.keys().collect::<Vec<_>>(), ["theory"]);
    let theory = &stuck["theory"];
    assert_eq!(theory.len(), 1);
    assert_eq!(theory[0].status, ConditionStatus::Rewrite);
    assert_eq!(theory[0].tries, 3);
}

#[test]
fn a_new_order_coaches_its_rewritten_drafts_again() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    end_an_order(&mut package);
    assert!(
        package.read("coach.json").is_some(),
        "the first order was coached"
    );
    plan(&mut package);
    assert!(package.read("coach.json").is_none());
    package
        .apply(StepOutcome::Session(session(&[(
            "drafts/theory.md",
            "# theory\nnew\n",
        )])))
        .expect("the rewritten theory");
    assert_eq!(package.next_action(), Action::Coach);
}

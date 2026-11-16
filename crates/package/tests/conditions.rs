//! Every move on the condition chart, and who may make it.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use package::{Actor, Condition, ConditionStatus, Finding, FindingId};

fn condition() -> Condition {
    Condition::open(
        1,
        Finding::new(
            "reviewer",
            "theory",
            "Concept 2",
            "correctness",
            "the sum is wrong",
            "fix the sum",
        ),
    )
}

fn self_verified() -> Condition {
    let mut c = condition();
    c.move_to(ConditionStatus::Edited, Actor::Repair, "changed line 40")
        .expect("open to edited");
    c.move_to(
        ConditionStatus::SelfVerified,
        Actor::Repair,
        "the sum now reads 6",
    )
    .expect("edited to self-verified");
    c
}

#[test]
fn self_verified_back_to_open_counts_a_try() {
    let mut c = self_verified();
    assert_eq!(c.tries, 0);
    c.move_to(
        ConditionStatus::Open,
        Actor::Engine,
        "the Reviewer says STILL OPEN",
    )
    .expect("back to open");
    assert_eq!(c.tries, 1);
    assert_eq!(c.status, ConditionStatus::Open);
    assert_eq!(c.log.len(), 3, "every change is logged with its evidence");
    assert_eq!(c.log[2].evidence, "the Reviewer says STILL OPEN");
}

#[test]
fn self_verified_to_closed_only_by_the_engine() {
    let mut c = self_verified();
    c.move_to(ConditionStatus::Closed, Actor::Engine, "FIXED at line 40")
        .expect("the engine closes");
    assert!(!c.blocks());
}

#[test]
fn the_repair_session_cannot_close() {
    let mut c = self_verified();
    let refused = c
        .move_to(ConditionStatus::Closed, Actor::Repair, "I fixed it")
        .expect_err("repair may not close");
    assert_eq!(refused.to, ConditionStatus::Closed);
    assert_eq!(c.status, ConditionStatus::SelfVerified);
    let mut open = condition();
    assert!(
        open.move_to(ConditionStatus::Closed, Actor::Engine, "skip the chart")
            .is_err(),
        "Open can't jump to Closed"
    );
}

#[test]
fn open_to_rewrite_after_the_third_try() {
    let mut c = condition();
    for _ in 0..3 {
        c.move_to(ConditionStatus::Edited, Actor::Repair, "edit")
            .expect("edit");
        c.move_to(ConditionStatus::SelfVerified, Actor::Repair, "evidence")
            .expect("verify");
        c.move_to(ConditionStatus::Open, Actor::Engine, "STILL OPEN")
            .expect("still open");
    }
    assert_eq!(c.tries, package::MAX_TRIES);
    c.move_to(ConditionStatus::Rewrite, Actor::Engine, "out of tries")
        .expect("rewrite");
    assert!(c.blocks());
}

#[test]
fn withdrawal_needs_a_second_reviewer_to_agree() {
    let mut c = condition();
    c.move_to(
        ConditionStatus::WithdrawalProposed,
        Actor::Reviewer,
        "the sum was right",
    )
    .expect("propose");
    assert!(
        c.move_to(
            ConditionStatus::Withdrawn,
            Actor::Reviewer,
            "I agree with myself"
        )
        .is_err()
    );
    c.move_to(
        ConditionStatus::Withdrawn,
        Actor::SecondReviewer,
        "the sum was right",
    )
    .expect("agree");
    assert!(!c.blocks());
    let mut d = condition();
    d.move_to(
        ConditionStatus::WithdrawalProposed,
        Actor::Reviewer,
        "maybe fine",
    )
    .expect("propose");
    d.move_to(ConditionStatus::Open, Actor::SecondReviewer, "it is wrong")
        .expect("disagree");
    assert_eq!(d.status, ConditionStatus::Open);
}

#[test]
fn a_finding_id_ignores_line_numbers_case_and_spacing() {
    let a = FindingId::new("Reviewer", "Theory", "Concept  2", "Correctness");
    let b = FindingId::new("reviewer", "theory", "concept 2", "correctness");
    assert_eq!(a, b);
    assert_eq!(a.as_str(), "reviewer/theory/concept-2/correctness");
}

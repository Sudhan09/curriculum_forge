//! The usage ledger counts each helper and its parent window apart, fills pending entries once, and only flags.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

mod common;

use common::{open, written};
use package::{Action, Package, UsageEntry, UsageState, Whose};

fn entry(session: &str, whose: Whose, tokens: u64, state: UsageState) -> UsageEntry {
    UsageEntry {
        session_id: session.to_string(),
        whose,
        role: "write-theory".to_string(),
        tool: "codex".to_string(),
        model: "gpt-6-luna".to_string(),
        input_tokens: tokens,
        cached_input_tokens: 0,
        output_tokens: 0,
        taken_unix: 1_000,
        handed_in_unix: Some(1_100),
        state,
    }
}

#[test]
fn a_week_over_its_usage_target_is_flagged_not_stopped() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    written(&mut package);
    let before = package.next_action();
    package
        .record_usage(entry(
            "P01-v1-0004-write-theory-a1",
            Whose::Helper,
            13_000_000,
            UsageState::Known,
        ))
        .expect("record");
    assert!(package.over_usage(12_000_000));
    assert_eq!(package.next_action(), before, "usage never stops a package");
    assert_eq!(before, Action::Examine);
}

#[test]
fn the_helper_and_its_window_count_apart_and_nothing_twice() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    let session = "P01-v1-0004-write-theory-a1";
    package
        .record_usage(entry(session, Whose::Helper, 100, UsageState::Known))
        .expect("helper");
    package
        .record_usage(entry(session, Whose::Window, 20, UsageState::Known))
        .expect("window");
    package
        .record_usage(entry(session, Whose::Helper, 100, UsageState::Known))
        .expect("the same entry again");
    assert_eq!(package.usage().tokens, 120);
}

#[test]
fn a_pending_entry_is_filled_once_and_never_changed_after() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    let session = "P01-v1-0004-write-theory-a1";
    package
        .record_usage(entry(session, Whose::Helper, 0, UsageState::Pending))
        .expect("pending");
    assert_eq!(package.usage().pending, 1);
    package
        .record_usage(entry(session, Whose::Helper, 500, UsageState::Known))
        .expect("known");
    package
        .record_usage(entry(session, Whose::Helper, 9_999, UsageState::Known))
        .expect("a later read");
    let usage = package.usage();
    assert_eq!(usage.tokens, 500);
    assert_eq!(usage.pending, 0);
}

#[test]
fn an_entry_with_no_matching_log_stays_unknown() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    package
        .record_usage(entry(
            "P01-v1-0004-write-theory-a2",
            Whose::Helper,
            0,
            UsageState::Unknown,
        ))
        .expect("unknown");
    assert_eq!(package.usage().unknown, 1);
}

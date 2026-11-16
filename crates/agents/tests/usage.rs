//! A job's usage from saved Codex session logs: the helper's turns and its parent window's, counted apart.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::path::PathBuf;

use agents::usage::{JobUsage, Reading, Tokens, read_codex};

fn logs() -> Vec<PathBuf> {
    vec![PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/codex")]
}

fn tokens(model: &str, input: u64, cached_input: u64, output: u64) -> Reading {
    Reading::Known(Tokens {
        model: model.to_string(),
        input,
        cached_input,
        output,
    })
}

#[test]
fn a_codex_helper_and_its_window_are_counted_apart() {
    assert_eq!(
        read_codex(&logs(), "P01-v1-0004-write-theory-a1", 0),
        JobUsage {
            helper: tokens("gpt-6-luna", 3_000, 8_000, 1_000),
            window: tokens("gpt-6-luna", 700, 2_900, 110),
        },
        "copied parent history, other turns and a longer job id are left out"
    );
}

#[test]
fn a_helper_whose_log_hasnt_ended_is_pending() {
    let usage = read_codex(&logs(), "P01-v1-0005-review-a1", 0);
    assert_eq!(usage.helper, Reading::Pending);
    assert_eq!(usage.window, Reading::Unknown);
}

#[test]
fn an_interrupted_helper_still_counts() {
    assert_eq!(
        read_codex(&logs(), "P01-v1-0006-close-a1", 0).helper,
        tokens("gpt-6.1-sol", 1_500, 500, 60)
    );
}

#[test]
fn usage_is_unknown_when_no_log_matches() {
    assert_eq!(
        read_codex(&logs(), "P01-v1-0099-review-a1", 0),
        JobUsage {
            helper: Reading::Unknown,
            window: Reading::Unknown,
        }
    );
    assert_eq!(
        read_codex(&logs(), "P01-v1-0004-write-theory-a1", u64::MAX).helper,
        Reading::Unknown,
        "logs older than the job are never read"
    );
}

#[test]
fn a_codex_helper_whose_task_is_sealed_is_found_by_its_job_folder() {
    assert_eq!(
        read_codex(&logs(), "P01-v1-0007-write-answers-a1", 0).helper,
        tokens("gpt-6-luna", 1_600, 1_900, 370),
        "its fix turn, which runs no tool, counts too"
    );
    assert_eq!(
        read_codex(&logs(), "P01-v1-0009-close-a1", 0).helper,
        tokens("gpt-6-luna", 600, 100, 40),
        "a continued helper's turn counts for the job it works on"
    );
}

#[test]
fn an_older_job_with_the_same_id_is_left_out() {
    let job = "P02-v1-0004-write-theory-a1";
    assert_eq!(
        read_codex(&logs(), job, 0).helper,
        tokens("gpt-6-luna", 300, 0, 0)
    );
    let ten_thirty = 1_794_738_600;
    assert_eq!(
        read_codex(&logs(), job, ten_thirty).helper,
        tokens("gpt-6-luna", 200, 0, 0),
        "only lines from the job's taken time on count"
    );
}

#[test]
fn a_helper_found_by_its_brief_keeps_its_correction_turns() {
    assert_eq!(
        read_codex(&logs(), "P02-v1-0005-review-a1", 0).helper,
        Reading::Pending,
        "the correction turn still runs"
    );
}

#[test]
fn another_jobs_brief_ends_a_reused_helpers_claim() {
    assert_eq!(
        read_codex(&logs(), "P03-v1-0003-review-a1", 0).helper,
        tokens("gpt-6-luna", 100, 0, 0)
    );
    assert_eq!(
        read_codex(&logs(), "P03-v1-0004-close-a1", 0).helper,
        tokens("gpt-6-luna", 40, 0, 0)
    );
}

#[test]
fn a_window_still_in_its_turn_is_pending() {
    assert_eq!(
        read_codex(&logs(), "P03-v1-0005-review-a1", 0).window,
        Reading::Pending,
        "the turn that handed the job in may still log tokens for it"
    );
}

#[test]
fn a_later_turn_that_names_the_job_keeps_the_window_pending_before_its_first_tokens() {
    assert_eq!(
        read_codex(&logs(), "P03-v1-0006-review-a1", 0).window,
        Reading::Pending,
        "the first turn ended, but the second named the job and hasn't logged its tokens yet"
    );
}

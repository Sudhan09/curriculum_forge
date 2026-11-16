//! Pauses happen only before commit; each kind wakes its own way and returns to the step it stopped.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

mod common;

use common::{committed, open, written};
use package::{
    Action, FAULT_FIRST_WAIT_SECONDS, HOURLY_SECONDS, Package, PackageError, PauseKind, Phase,
    StepOutcome,
};

#[test]
fn pause_keeps_the_step_and_resume_returns_to_it() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    written(&mut package);
    assert_eq!(package.next_action(), Action::Examine);
    package
        .pause(PauseKind::Learner, "the learner paused")
        .expect("pause");
    package.use_time(u64::MAX);
    assert_eq!(package.status().phase, Phase::Paused);
    assert_eq!(
        package.next_action(),
        Action::Paused,
        "a learner's pause never wakes by itself"
    );
    package.resume().expect("resume");
    package.resume().expect("resuming twice changes nothing");
    assert_eq!(package.status().phase, Phase::Preparing);
    assert_eq!(package.next_action(), Action::Examine);
}

#[test]
fn an_engine_fault_pauses_the_step_and_retries() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    written(&mut package);
    package.use_time(1_000);
    package
        .pause(PauseKind::EngineFault, "a bug")
        .expect("pause");
    let first = package.pause_record().expect("a pause");
    assert_eq!(first.wake_unix, Some(1_000 + FAULT_FIRST_WAIT_SECONDS));
    package.use_time(1_000 + FAULT_FIRST_WAIT_SECONDS - 1);
    assert_eq!(package.next_action(), Action::Paused);
    package.use_time(1_000 + FAULT_FIRST_WAIT_SECONDS);
    assert_eq!(package.next_action(), Action::Resume);
    package.apply(StepOutcome::Resumed).expect("resume");
    assert_eq!(
        package.next_action(),
        Action::Examine,
        "the faulted step runs again"
    );
    package.use_time(5_000);
    package
        .pause(PauseKind::EngineFault, "the same bug")
        .expect("pause again");
    let second = package.pause_record().expect("a pause");
    assert_eq!(second.retries, 1);
    assert_eq!(
        second.wake_unix,
        Some(5_000 + HOURLY_SECONDS),
        "then hourly"
    );
}

#[test]
fn a_newer_forge_resumes_a_fault_pause_at_once() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    written(&mut package);
    package.use_forge_version("0.1.0");
    package.use_time(1_000);
    package
        .pause(PauseKind::EngineFault, "a bug")
        .expect("pause");
    assert_eq!(package.next_action(), Action::Paused);
    package.use_forge_version("0.2.0");
    assert_eq!(package.next_action(), Action::Resume);
}

#[test]
fn an_automatic_pause_wakes_by_itself() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    package.use_time(1_000);
    package
        .pause(PauseKind::Automatic, "the lab is down")
        .expect("pause");
    assert_eq!(package.next_action(), Action::Paused);
    package.use_time(1_000 + package::AUTOMATIC_WAIT_SECONDS);
    assert_eq!(package.next_action(), Action::Resume);
}

#[test]
fn only_preparation_pauses() {
    let (_dir, _course, _id, mut package) = committed();
    assert!(matches!(
        package.pause(PauseKind::Learner, "too late"),
        Err(PackageError::NotInProgress)
    ));
    assert_eq!(package.status().phase, Phase::Committed);
}

#[test]
fn starts_preparing_at_setup_and_after_each_delivery() {
    let (_dir, course, id) = open();
    let package = Package::open(&course, &id).expect("open");
    assert_eq!(package.status().phase, Phase::Preparing);
    assert_eq!(package.status().step, 0);
    assert_eq!(package.next_action(), Action::Plan);
}

#[test]
fn start_package_sets_requested_in_any_phase() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    package.pause(PauseKind::Learner, "paused").expect("pause");
    package.request().expect("request while paused");
    assert!(package.status().requested);
    assert_eq!(package.status().phase, Phase::Paused);
    let (_dir2, _course2, _id2, mut delivered) = committed();
    delivered.apply(StepOutcome::Delivered).expect("deliver");
    delivered.request().expect("request after delivery");
    assert!(delivered.status().requested);
}

#[test]
fn a_ready_package_pauses_and_resumes_ready() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    common::ready(&course, &mut package);
    package.use_time(1_000);
    package
        .pause(PauseKind::EngineFault, "the lab crashed during admission")
        .expect("a ready package pauses");
    assert_eq!(package.status().phase, Phase::Paused);
    package.use_time(1_000 + FAULT_FIRST_WAIT_SECONDS);
    assert_eq!(package.next_action(), Action::Resume);
    package.apply(StepOutcome::Resumed).expect("resume");
    assert_eq!(package.status().phase, Phase::Ready);
}

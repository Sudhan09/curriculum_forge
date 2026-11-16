//! Commit pre-writes the whole delivery; Deliver only renames, and a crash mid-way finishes on the next open.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

mod common;

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use common::committed;
use package::{CommitRecord, CommitStage, Package, Phase, StepOutcome};

fn assert_delivered(package: &Package) {
    assert_eq!(package.status().phase, Phase::Delivered);
    assert_eq!(package.state().version, 1);
    for kind in ["theory", "practical", "answers"] {
        assert!(
            package.read(&format!("delivered/v1/{kind}.md")).is_some(),
            "{kind} is delivered"
        );
    }
    assert!(package.read("delivered/v1/page.html").is_some());
    assert_eq!(
        package.read("delivered/current").as_deref(),
        Some(&b"v1\n"[..])
    );
    let dir = package.dir();
    for gone in [
        "reserve.bin",
        "publication.json",
        "publication.started.json",
        "publication-state.json",
        "delivered/v1.pending",
        "delivered/current.pending",
    ] {
        assert!(!dir.join(gone).exists(), "{gone} is left behind");
    }
}

fn raw_phase(dir: &Path) -> String {
    let state: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("state.json")).expect("state.json"))
            .expect("it parses");
    state["phase"].as_str().unwrap_or_default().to_string()
}

#[test]
fn a_crash_mid_publication_finishes_from_the_prewritten_journal() {
    let (_dir, course, id, mut package) = committed();
    package
        .publish_until(CommitStage::FirstFileRenamed)
        .expect("the first rename");
    assert!(package.dir().join("delivered/v1").is_dir());
    assert!(package.dir().join("delivered/current.pending").exists());
    drop(package);
    let reopened = Package::open(&course, &id).expect("reopen");
    assert_delivered(&reopened);
}

#[test]
fn the_reserve_is_released_only_after_state_is_durable() {
    let (_dir, course, id, mut package) = committed();
    package
        .publish_until(CommitStage::FilesRenamed)
        .expect("every rename");
    let dir = package.dir().to_path_buf();
    assert!(
        dir.join("reserve.bin").exists(),
        "the reserve outlives the renames"
    );
    assert_eq!(raw_phase(&dir), "committed");
    package
        .publish_until(CommitStage::StateWritten)
        .expect("the state");
    assert_eq!(raw_phase(&dir), "delivered");
    assert!(
        dir.join("reserve.bin").exists(),
        "released only after the state"
    );
    drop(package);
    let reopened = Package::open(&course, &id).expect("reopen");
    assert_delivered(&reopened);
}

/// Delivery writes no new file: every delivered file and state.json are the very files commit wrote, renamed.
#[test]
fn delivery_succeeds_on_a_full_disk_after_commit() {
    let (_dir, _course, _id, mut package) = committed();
    let dir = package.dir().to_path_buf();
    let inode = |path: &str| fs::metadata(dir.join(path)).expect(path).ino();
    let theory = inode("delivered/v1.pending/theory.md");
    let state = inode("publication-state.json");
    package.apply(StepOutcome::Delivered).expect("deliver");
    assert_delivered(&package);
    assert_eq!(inode("delivered/v1/theory.md"), theory);
    assert_eq!(inode("state.json"), state);
}

#[test]
fn commit_is_written_once_and_its_deadline_never_moves() {
    let (_dir, course, id, package) = committed();
    let deadline = |p: &Package| {
        serde_json::from_slice::<CommitRecord>(&p.read("commit.json").expect("commit.json"))
            .expect("it parses")
            .deadline_unix
    };
    assert_eq!(deadline(&package), 1_000 + 3_600);
    drop(package);
    for _restart in 0..2 {
        let reopened = Package::open(&course, &id).expect("reopen");
        assert_eq!(
            deadline(&reopened),
            4_600,
            "a restart never resets the deadline"
        );
    }
}

#[test]
fn usage_recorded_after_commit_survives_delivery() {
    let (_dir, _course, _id, mut package) = common::committed();
    package.use_time(5_000);
    let before = package.state().step;
    package
        .record_usage(package::UsageEntry {
            session_id: "P01-v1-0009-review-a1".to_string(),
            whose: package::Whose::Helper,
            role: "review".to_string(),
            tool: "codex".to_string(),
            model: "gpt-6-luna".to_string(),
            input_tokens: 40,
            cached_input_tokens: 0,
            output_tokens: 2,
            taken_unix: 1_000,
            handed_in_unix: Some(1_100),
            state: package::UsageState::Known,
        })
        .expect("usage after commit");
    assert_eq!(package.next_action(), package::Action::Deliver);
    package
        .apply(package::StepOutcome::Delivered)
        .expect("deliver");
    assert!(
        package.state().step > before + 1,
        "delivery takes a new step number"
    );
    assert_eq!(package.usage().tokens, 42, "the usage entry is still there");
}

#[test]
fn the_fallback_delivery_refuses_a_changed_certified_file() {
    let (_dir, _course, _id, mut package) = committed();
    fs::write(
        package.dir().join("delivered/v1.pending/theory.md"),
        "# Changed after certification\n",
    )
    .expect("change the pending theory");
    assert!(package.deliver_now().is_err());
    assert_eq!(
        package.status().phase,
        Phase::Committed,
        "nothing was delivered"
    );
    assert!(!package.dir().join("delivered/v1").exists());
}

#[test]
fn a_post_commit_step_that_cannot_finish_leaves_the_last_durable_state() {
    let (_dir, course, id, mut package) = committed();
    fs::create_dir_all(package.dir().join("tailoring.json")).expect("block tailoring.json");
    package.use_time(1_100);
    assert_eq!(package.next_action(), package::Action::StartTailoring(1));
    match package.apply(StepOutcome::TailoringStarted) {
        Err(package::PackageError::Files(_)) => {}
        other => panic!("the rename onto a folder should fail: {other:?}"),
    }
    drop(package);
    let mut reopened = Package::open(&course, &id).expect("the reopen drops the stuck journal");
    assert_eq!(reopened.status().phase, Phase::Committed);
    reopened
        .deliver_now()
        .expect("deliver the certified version");
    assert_delivered(&reopened);
}

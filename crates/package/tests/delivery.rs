//! Commit pre-writes the whole delivery; Deliver only renames, and a crash mid-way finishes on the next open.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

mod common;

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use common::{open, written};
use course::{Course, PackageId};
use package::{
    AdmissionFacts, CommitRecord, CommitStage, Examination, Package, Phase, StepOutcome,
};

/// A package committed at 1000 seconds with a 60-minute tailoring window.
fn committed() -> (testkit::TempDir, Course, PackageId, Package) {
    let (dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    written(&mut package);
    package
        .apply(StepOutcome::Examined(Examination::default()))
        .expect("examine");
    package.apply(StepOutcome::Merged).expect("merge");
    package.apply(StepOutcome::Accepted).expect("accept");
    let documents = package::DOCUMENTS
        .iter()
        .map(|kind| ((*kind).to_string(), format!("# {kind}\n")))
        .collect();
    let page = page::build(&course, &documents).expect("the page verifies");
    package
        .apply(StepOutcome::Certified { page })
        .expect("certify");
    package.request().expect("the learner asks");
    package
        .apply(StepOutcome::Admission(AdmissionFacts {
            lab_images_present: true,
            runs_replay: true,
            disk_has_room: true,
        }))
        .expect("admit");
    package
        .apply(StepOutcome::Committed {
            at_unix: 1_000,
            tailor_minutes: 60,
        })
        .expect("commit");
    assert_eq!(package.status().phase, Phase::Committed);
    (dir, course, id, package)
}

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

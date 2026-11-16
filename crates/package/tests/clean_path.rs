//! A package with no findings goes from Plan to a delivered first version.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use course::{Course, PackageId};
use package::{
    Action, AdmissionFacts, Examination, Package, Phase, Recordings, SessionOutcome, StepOutcome,
};

fn files(pairs: &[(&str, &str)]) -> SessionOutcome {
    SessionOutcome {
        files: pairs
            .iter()
            .map(|(p, t)| ((*p).to_string(), t.as_bytes().to_vec()))
            .collect(),
    }
}

const ALL_FACTS: AdmissionFacts = AdmissionFacts {
    lab_images_present: true,
    runs_replay: true,
    disk_has_room: true,
};

/// The canned outcome a working engine would hand back for each clean-path action.
fn outcome_for(action: &Action) -> StepOutcome {
    match action {
        Action::Plan => StepOutcome::Planned {
            brief: b"{}".to_vec(),
        },
        Action::WriteCode => StepOutcome::Session(files(&[("code/double.py", "print(2 * 3)\n")])),
        Action::Record => StepOutcome::Recorded(Recordings {
            runs: BTreeMap::from([("a".repeat(64), br#"{"exit_code": 0}"#.to_vec())]),
        }),
        Action::WriteDocument(kind) => StepOutcome::Session(files(&[(
            &format!("drafts/{kind}.md"),
            &format!("# {kind}\n"),
        )])),
        Action::Coach => StepOutcome::Session(files(&[])),
        Action::Examine => StepOutcome::Examined(Examination::default()),
        Action::Merge => StepOutcome::Merged,
        Action::Accept => StepOutcome::Accepted,
        Action::Certify => StepOutcome::Certified { page: page() },
        Action::Admit => StepOutcome::Admission(ALL_FACTS),
        Action::Commit => StepOutcome::Committed {
            at_unix: 1_000,
            tailor_minutes: 60,
        },
        Action::Deliver => StepOutcome::Delivered,
        Action::Repair
        | Action::Close
        | Action::SecondReview
        | Action::Fault(_)
        | Action::Resume
        | Action::StartTailoring(_)
        | Action::Tailor(_)
        | Action::Paused
        | Action::Wait
        | Action::Done(_) => {
            panic!("{action:?} is not on the clean path")
        }
    }
}

/// A real verified page: package takes no other.
fn page() -> package::VerifiedPage {
    let (_dir, course, _id) = open();
    let documents = package::DOCUMENTS
        .iter()
        .map(|kind| ((*kind).to_string(), format!("# {kind}\n")))
        .collect();
    page::build(&course, &documents).expect("the page verifies")
}

fn open() -> (testkit::TempDir, Course, PackageId) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    (dir, course, id)
}

#[test]
fn the_clean_path_ends_delivered() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open P01");
    package.request().expect("the learner asks");
    let mut seen = Vec::new();
    loop {
        let action = package.next_action();
        if let Action::Done(version) = action {
            assert_eq!(version, 1);
            break;
        }
        assert!(seen.len() < 30, "the clean path never ended: {seen:?}");
        package
            .apply(outcome_for(&action))
            .expect("each clean outcome applies");
        seen.push(action);
    }
    assert_eq!(
        seen,
        vec![
            Action::Plan,
            Action::WriteCode,
            Action::Record,
            Action::WriteDocument("theory"),
            Action::WriteDocument("practical"),
            Action::WriteDocument("answers"),
            Action::Coach,
            Action::Examine,
            Action::Merge,
            Action::Accept,
            Action::Certify,
            Action::Admit,
            Action::Commit,
            Action::Deliver,
        ]
    );
    let delivered = package.dir().join("delivered/v1");
    for file in ["theory.md", "practical.md", "answers.md", "page.html"] {
        assert!(delivered.join(file).is_file(), "delivered/v1 lacks {file}");
    }
    assert_eq!(
        package.read("delivered/current").as_deref(),
        Some(&b"v1\n"[..])
    );
    let commit: package::CommitRecord =
        serde_json::from_slice(&package.read("commit.json").expect("commit.json"))
            .expect("it parses");
    assert_eq!(commit.deadline_unix, 1_000 + 3_600);
    assert_eq!(package.status().phase, Phase::Delivered);
}

#[test]
fn a_ready_package_waits_until_the_learner_asks() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open P01");
    while package.status().phase != Phase::Ready {
        let action = package.next_action();
        package.apply(outcome_for(&action)).expect("apply");
    }
    assert_eq!(package.next_action(), Action::Wait);
    package.request().expect("the learner asks");
    assert_eq!(package.next_action(), Action::Admit);
}

#[test]
fn an_outcome_for_another_action_is_rejected() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open P01");
    assert_eq!(package.next_action(), Action::Plan);
    assert!(package.apply(StepOutcome::Delivered).is_err());
    assert_eq!(
        package.status().step,
        0,
        "a rejected outcome commits nothing"
    );
}

#[test]
fn a_refused_admission_for_a_full_disk_pauses() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open P01");
    package.request().expect("the learner asks");
    while package.next_action() != Action::Admit {
        let action = package.next_action();
        package.apply(outcome_for(&action)).expect("apply");
    }
    let no_room = AdmissionFacts {
        disk_has_room: false,
        ..ALL_FACTS
    };
    package
        .apply(StepOutcome::Admission(no_room))
        .expect("a refusal applies");
    assert_eq!(
        package.status().phase,
        Phase::Paused,
        "a full disk is an automatic pause"
    );
    assert_ne!(package.next_action(), Action::Commit);
}

#[test]
fn applying_after_a_reopen_continues_from_the_committed_step() {
    let (_dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open P01");
    package.apply(outcome_for(&Action::Plan)).expect("plan");
    package
        .apply(outcome_for(&Action::WriteCode))
        .expect("code");
    drop(package);
    let reopened = Package::open(&course, &id).expect("reopen P01");
    assert_eq!(reopened.next_action(), Action::Record);
}

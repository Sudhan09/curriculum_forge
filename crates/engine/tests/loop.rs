//! The whole loop with fakes: the fixture package goes from start to a delivered page.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::time::Duration;

use agents::{AgentSettings, Agents};
use course::{Course, PackageId};
use engine::{Context, OnFirstUse, Outcome, run_package};
use package::{
    Action, AdmissionFacts, Examination, Package, Recordings, SessionOutcome, StepOutcome,
};
use runs::Runs;
use testkit::{FakeClock, FakeDesk, FakeLab, TempDir};

fn agents(desk: &TempDir) -> OnFirstUse<Agents<FakeDesk>> {
    let desk_dir = desk.path().to_path_buf();
    OnFirstUse::new(move || {
        Ok(Agents::new(
            FakeDesk::default(),
            AgentSettings {
                desk_dir: desk_dir.clone(),
                job_minutes: 30,
                poll_every: Duration::from_secs(5),
            },
        ))
    })
}

fn fixture() -> (TempDir, TempDir, Course, PackageId) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let desk = TempDir::new("desk").expect("a desk folder");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    (dir, desk, course, id)
}

#[test]
fn delivered_with_no_conditions() {
    let (_dir, desk, course, id) = fixture();
    Package::open(&course, &id)
        .expect("open P01")
        .request()
        .expect("the learner asks");
    let agents = agents(&desk);
    let runs = OnFirstUse::new(|| Ok(Runs::new(FakeLab::default())));
    let clock = FakeClock::at(1_000);
    let ctx = Context {
        course: &course,
        agents: &agents,
        runs: &runs,
        clock: &clock,
        tailor_minutes: 60,
    };
    assert_eq!(
        run_package(&ctx, &id).expect("the loop ends"),
        Outcome::Delivered(1)
    );
    let delivered = course.dir().join("packages/P01/delivered/v1");
    for file in ["theory.md", "practical.md", "answers.md", "page.html"] {
        assert!(delivered.join(file).is_file(), "delivered/v1 lacks {file}");
    }
    let page = std::fs::read_to_string(delivered.join("page.html")).expect("the page");
    assert!(page.contains("Content-Security-Policy"));
}

#[test]
fn a_package_nobody_asked_for_stops_ready() {
    let (_dir, desk, course, id) = fixture();
    let agents = agents(&desk);
    let runs = OnFirstUse::new(|| Ok(Runs::new(FakeLab::default())));
    let clock = FakeClock::at(1_000);
    let ctx = Context {
        course: &course,
        agents: &agents,
        runs: &runs,
        clock: &clock,
        tailor_minutes: 60,
    };
    assert_eq!(
        run_package(&ctx, &id).expect("the loop ends"),
        Outcome::Ready
    );
}

#[test]
fn a_committed_package_delivers_without_making_the_agents_or_the_lab() {
    let (_dir, _desk, course, id) = fixture();
    let mut package = Package::open(&course, &id).expect("open P01");
    package.request().expect("the learner asks");
    loop {
        let action = package.next_action();
        let outcome = match action {
            Action::Plan => StepOutcome::Planned {
                brief: b"{}".to_vec(),
            },
            Action::WriteCode => session("code/double.py", "print(6)\n"),
            Action::Record => StepOutcome::Recorded(Recordings {
                runs: BTreeMap::from([("a".repeat(64), br#"{"exit_code": 0}"#.to_vec())]),
            }),
            Action::WriteDocument(kind) => session(&format!("drafts/{kind}.md"), "# Text\n"),
            Action::Coach => session("drafts/theory.md", "# Text\n"),
            Action::Examine => StepOutcome::Examined(Examination::default()),
            Action::Merge => StepOutcome::Merged,
            Action::Accept => StepOutcome::Accepted,
            Action::Certify => {
                let documents = package::DOCUMENTS
                    .iter()
                    .map(|kind| ((*kind).to_string(), "# Text\n".to_string()))
                    .collect();
                StepOutcome::Certified {
                    page: page::build(&course, &documents).expect("the page verifies"),
                }
            }
            Action::Admit => StepOutcome::Admission(AdmissionFacts {
                lab_images_present: true,
                runs_replay: true,
                disk_has_room: true,
            }),
            Action::Commit => StepOutcome::Committed {
                at_unix: 1_000,
                tailor_minutes: 60,
            },
            Action::Deliver => break,
            other => panic!("unexpected {other:?}"),
        };
        package.apply(outcome).expect("apply");
    }
    drop(package);
    let broken_agents: OnFirstUse<Agents<FakeDesk>> =
        OnFirstUse::new(|| Err("no window, no desk".to_string()));
    let broken_runs: OnFirstUse<Runs<FakeLab>> =
        OnFirstUse::new(|| Err("no Podman, no Docker".to_string()));
    let clock = FakeClock::at(2_000);
    let ctx = Context {
        course: &course,
        agents: &broken_agents,
        runs: &broken_runs,
        clock: &clock,
        tailor_minutes: 60,
    };
    assert_eq!(
        run_package(&ctx, &id).expect("delivery needs neither"),
        Outcome::Delivered(1)
    );
}

fn session(path: &str, text: &str) -> StepOutcome {
    StepOutcome::Session(SessionOutcome {
        files: BTreeMap::from([(path.to_string(), text.as_bytes().to_vec())]),
    })
}

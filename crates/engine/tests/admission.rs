//! Admission facts come from this computer: the lab images, a replay of the recorded runs, and disk room.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::Duration;

use agents::{AgentSettings, Agents};
use course::{Course, PackageId};
use engine::{Context, OnFirstUse, Outcome, run_package};
use package::{Package, PauseKind, Refusal};
use runs::Runs;
use testkit::{FakeClock, FakeDesk, FakeLab, TempDir};

struct Fixture {
    _dir: TempDir,
    desk_dir: TempDir,
    course: Course,
    id: PackageId,
}

fn fixture() -> Fixture {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let desk_dir = TempDir::new("desk").expect("a desk folder");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    Package::open(&course, &id)
        .expect("open P01")
        .request()
        .expect("the learner asks");
    Fixture {
        _dir: dir,
        desk_dir,
        course,
        id,
    }
}

/// Runs the loop over a fake lab that lacks the given images and prints the given outputs first.
fn run(f: &Fixture, missing: &[String], outputs: &[&str]) -> (Outcome, usize) {
    let desk_dir = f.desk_dir.path().to_path_buf();
    let agents = OnFirstUse::new(move || {
        Ok(Agents::new(
            FakeDesk::default(),
            AgentSettings {
                desk_dir: desk_dir.clone(),
                job_minutes: 30,
                poll_every: Duration::from_secs(5),
            },
        ))
    });
    let missing = missing.to_vec();
    let outputs: VecDeque<String> = outputs.iter().map(|s| (*s).to_string()).collect();
    let runs = OnFirstUse::new(move || {
        Ok(Runs::new(FakeLab {
            missing: missing.clone(),
            outputs: Mutex::new(outputs.clone()),
            ..FakeLab::default()
        }))
    });
    let clock = FakeClock::at(1_000);
    let ctx = Context {
        course: &f.course,
        agents: &agents,
        runs: &runs,
        clock: &clock,
        tailor_minutes: 60,
    };
    let outcome = run_package(&ctx, &f.id).expect("the loop ends");
    let lab_runs = runs
        .get()
        .expect("the lab was made")
        .lab()
        .specs
        .lock()
        .map(|specs| specs.len())
        .unwrap_or_default();
    (outcome, lab_runs)
}

fn refusal(f: &Fixture) -> Vec<String> {
    let bytes = std::fs::read(f.course.dir().join("packages/P01/admission-refused.json"))
        .expect("a refusal");
    serde_json::from_slice::<Refusal>(&bytes)
        .expect("a valid refusal")
        .stale
}

fn python_image(course: &Course) -> String {
    course
        .lab()
        .images
        .get("python")
        .expect("the fixture names a python image")
        .clone()
}

#[test]
fn a_missing_lab_image_refuses_admission() {
    let f = fixture();
    let (outcome, _) = run(&f, &[python_image(&f.course)], &[]);
    assert_eq!(outcome, Outcome::Paused);
    assert!(refusal(&f).contains(&package::admission::LAB.to_string()));
    let package = Package::open(&f.course, &f.id).expect("open P01");
    assert_eq!(
        package.pause_record().map(|p| p.kind),
        Some(PauseKind::Automatic)
    );
    assert!(!f.course.dir().join("packages/P01/delivered").exists());
}

#[test]
fn a_run_that_does_not_replay_is_recorded_again() {
    let f = fixture();
    let (outcome, lab_runs) = run(&f, &[], &["6\n", "6\n", "7\n"]);
    assert_eq!(outcome, Outcome::Delivered(1));
    assert_eq!(
        refusal(&f),
        vec![package::admission::RUNS.to_string()],
        "only the runs were stale"
    );
    assert_eq!(
        lab_runs, 6,
        "record twice, a failed replay, record twice again, replay"
    );
}

#[test]
fn a_disk_without_room_refuses_admission() {
    let f = fixture();
    std::fs::create_dir_all(f.course.dir().join("packages/P01/admission-probe.tmp"))
        .expect("block the probe's path");
    let (outcome, _) = run(&f, &[], &[]);
    assert_eq!(outcome, Outcome::Paused);
    assert_eq!(refusal(&f), vec![package::admission::DISK.to_string()]);
}

#[test]
fn an_admitted_package_leaves_no_probe_behind() {
    let f = fixture();
    let (outcome, lab_runs) = run(&f, &[], &[]);
    assert_eq!(outcome, Outcome::Delivered(1));
    assert_eq!(lab_runs, 3, "one recording made twice and one replay");
    assert!(
        !f.course
            .dir()
            .join("packages/P01/admission-probe.tmp")
            .exists()
    );
}

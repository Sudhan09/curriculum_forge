//! Faults, lab, disk and file errors pause only the step they hit; after commit nothing pauses.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::sync::atomic::AtomicU32;
use std::time::Duration;

use agents::{AgentSettings, Agents};
use course::{Course, PackageId};
use engine::{Clock, Context, EngineError, OnFirstUse, Outcome, run_package};
use package::{
    Action, AdmissionFacts, Examination, Package, PauseKind, PauseRecord, Recordings,
    SessionOutcome, StepOutcome,
};
use runs::Runs;
use testkit::{FakeClock, FakeDesk, FakeLab, TempDir};

struct Fixture {
    _dir: TempDir,
    desk_dir: TempDir,
    course: Course,
    id: PackageId,
    clock: FakeClock,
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
        clock: FakeClock::at(1_000),
    }
}

fn working_agents(f: &Fixture) -> OnFirstUse<Agents<FakeDesk>> {
    let desk_dir = f.desk_dir.path().to_path_buf();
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

fn run_with(
    f: &Fixture,
    agents: &OnFirstUse<Agents<FakeDesk>>,
    runs: &OnFirstUse<Runs<FakeLab>>,
) -> Result<Outcome, EngineError> {
    let ctx = Context {
        course: &f.course,
        agents,
        runs,
        clock: &f.clock,
        tailor_minutes: 60,
    };
    run_package(&ctx, &f.id)
}

fn lab_that_panics(times: u32) -> OnFirstUse<Runs<FakeLab>> {
    OnFirstUse::new(move || {
        Ok(Runs::new(FakeLab {
            panics: AtomicU32::new(times),
            ..FakeLab::default()
        }))
    })
}

fn pause(f: &Fixture) -> PauseRecord {
    Package::open(&f.course, &f.id)
        .expect("open P01")
        .pause_record()
        .expect("a pause in force")
}

/// Takes the package by hand to Committed, with its deadline an hour after 1,000.
fn committed(f: &Fixture) {
    let mut package = Package::open(&f.course, &f.id).expect("open P01");
    let session = |path: &str, text: &str| {
        StepOutcome::Session(SessionOutcome {
            files: BTreeMap::from([(path.to_string(), text.as_bytes().to_vec())]),
        })
    };
    loop {
        let outcome = match package.next_action() {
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
                    page: page::build(&f.course, &documents).expect("the page verifies"),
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
            _ => break,
        };
        package.apply(outcome).expect("apply");
    }
}

#[test]
fn no_error_after_commit_pauses() {
    let f = fixture();
    committed(&f);
    let broken_agents: OnFirstUse<Agents<FakeDesk>> =
        OnFirstUse::new(|| Err("no window, no desk".to_string()));
    let broken_runs: OnFirstUse<Runs<FakeLab>> =
        OnFirstUse::new(|| Err("no Podman, no Docker".to_string()));
    assert_eq!(
        run_with(&f, &broken_agents, &broken_runs).expect("the loop ends"),
        Outcome::Delivered(1)
    );
    let package = Package::open(&f.course, &f.id).expect("open P01");
    assert!(package.pause_record().is_none());
    let record = package.tailoring();
    assert_eq!(record.attempts.len(), 3, "every attempt was used");
    assert!(
        record
            .attempts
            .iter()
            .all(|a| a.result.as_deref() == Some("dead"))
    );
}

#[test]
fn a_panic_after_commit_kills_the_attempt_and_delivers() {
    let f = fixture();
    committed(&f);
    let panicking_runs: OnFirstUse<Runs<FakeLab>> =
        OnFirstUse::new(|| panic!("a planted bug while making the lab"));
    assert_eq!(
        run_with(&f, &working_agents(&f), &panicking_runs).expect("the loop ends"),
        Outcome::Delivered(1)
    );
}

#[test]
fn a_bug_is_an_engine_fault_pause_for_that_step() {
    let f = fixture();
    let outcome = run_with(&f, &working_agents(&f), &lab_that_panics(1)).expect("the loop ends");
    assert_eq!(outcome, Outcome::Paused);
    let record = pause(&f);
    assert_eq!(record.kind, PauseKind::EngineFault);
    assert_eq!(record.action, "Record");
    assert!(record.reason.contains("a planted bug in the lab"));
    let package = Package::open(&f.course, &f.id).expect("open P01");
    assert!(
        package.read("code/double.py").is_some(),
        "the code step stays done"
    );
}

#[test]
fn a_fault_retries_after_ten_minutes_then_hourly() {
    let f = fixture();
    let agents = working_agents(&f);
    let runs = lab_that_panics(2);
    assert_eq!(run_with(&f, &agents, &runs).expect("ends"), Outcome::Paused);
    assert_eq!(pause(&f).wake_unix, Some(1_000 + 10 * 60));
    f.clock.sleep(Duration::from_secs(10 * 60));
    assert_eq!(run_with(&f, &agents, &runs).expect("ends"), Outcome::Paused);
    let second = pause(&f);
    assert_eq!(second.retries, 1);
    assert_eq!(second.wake_unix, Some(1_600 + 60 * 60), "then hourly");
    f.clock.sleep(Duration::from_secs(60 * 60));
    assert_eq!(
        run_with(&f, &agents, &runs).expect("ends"),
        Outcome::Delivered(1)
    );
}

#[test]
fn a_lab_that_cannot_be_made_pauses_automatically() {
    let f = fixture();
    let no_lab: OnFirstUse<Runs<FakeLab>> =
        OnFirstUse::new(|| Err("Please install or start Docker or Podman".to_string()));
    assert_eq!(
        run_with(&f, &working_agents(&f), &no_lab).expect("ends"),
        Outcome::Paused
    );
    let record = pause(&f);
    assert_eq!(record.kind, PauseKind::Automatic);
    assert!(record.reason.contains("Docker or Podman"));
}

#[test]
fn an_unusable_desk_folder_pauses_with_its_path() {
    let f = fixture();
    let blocked = f.desk_dir.path().join("blocked");
    std::fs::write(&blocked, "a file where the desk folder should be").expect("block it");
    let agents = OnFirstUse::new(move || {
        Ok(Agents::new(
            FakeDesk::default(),
            AgentSettings {
                desk_dir: blocked.clone(),
                job_minutes: 30,
                poll_every: Duration::from_secs(5),
            },
        ))
    });
    let runs = OnFirstUse::new(|| Ok(Runs::new(FakeLab::default())));
    assert_eq!(run_with(&f, &agents, &runs).expect("ends"), Outcome::Paused);
    let record = pause(&f);
    assert_eq!(record.kind, PauseKind::Automatic);
    assert!(record.reason.contains("blocked"), "{}", record.reason);
}

#[test]
fn unreadable_state_is_returned_never_guessed() {
    let f = fixture();
    std::fs::write(f.course.dir().join("packages/P01/state.json"), "not json")
        .expect("break the state");
    let runs = OnFirstUse::new(|| Ok(Runs::new(FakeLab::default())));
    let result = run_with(&f, &working_agents(&f), &runs);
    assert!(matches!(
        result,
        Err(EngineError::Package(package::PackageError::Data { .. }))
    ));
    assert_eq!(
        std::fs::read_to_string(f.course.dir().join("packages/P01/state.json"))
            .expect("the state file"),
        "not json",
        "nothing overwrote it"
    );
}

#[test]
fn a_write_that_fails_after_commit_still_delivers() {
    let f = fixture();
    committed(&f);
    let step = Package::open(&f.course, &f.id)
        .expect("open P01")
        .state()
        .step;
    let blocked = f.course.dir().join(format!(
        "packages/P01/tailoring.json.forge-tmp-{}",
        step + 1
    ));
    std::fs::create_dir_all(&blocked).expect("block the next write");
    let runs = OnFirstUse::new(|| Ok(Runs::new(FakeLab::default())));
    assert_eq!(
        run_with(&f, &working_agents(&f), &runs).expect("the loop ends"),
        Outcome::Delivered(1)
    );
    let package = Package::open(&f.course, &f.id).expect("open P01");
    assert!(
        package.tailoring().attempts.is_empty(),
        "no attempt was written"
    );
    assert!(package.read("delivered/v1/theory.md").is_some());
}

#[test]
fn a_changed_check_takes_effect_on_a_ready_package() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let desk_dir = TempDir::new("desk").expect("a desk folder");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    let f = Fixture {
        _dir: dir,
        desk_dir,
        course,
        id,
        clock: FakeClock::at(1_000),
    };
    let runs = OnFirstUse::new(|| Ok(Runs::new(FakeLab::default())));
    assert_eq!(
        run_with(&f, &working_agents(&f), &runs).expect("the loop ends"),
        Outcome::Ready
    );
    let settings = f.course.dir().join("course.json");
    let text = std::fs::read_to_string(&settings).expect("course.json");
    std::fs::write(&settings, text.replace("\"theory\": 30", "\"theory\": 31"))
        .expect("a new rule");
    let course = Course::open(f.course.dir()).expect("the changed course loads");
    let mut package = Package::open(&course, &f.id).expect("open P01");
    package.request().expect("the learner asks");
    drop(package);
    let f = Fixture { course, ..f };
    let runs = OnFirstUse::new(|| Ok(Runs::new(FakeLab::default())));
    assert_eq!(
        run_with(&f, &working_agents(&f), &runs).expect("the loop ends"),
        Outcome::Delivered(1)
    );
    let certificate: package::Certificate = serde_json::from_slice(
        &Package::open(&f.course, &f.id)
            .expect("open P01")
            .read("certificate.json")
            .expect("a certificate"),
    )
    .expect("it parses");
    let (_, rule, _) = &checks::versions(&f.course, Some(&f.id))["lines"];
    assert_eq!(
        &certificate.checks["lines"].rule_data_hash, rule,
        "the delivered certificate binds the changed rule"
    );
}

#[test]
fn a_post_commit_rename_that_never_finishes_still_delivers() {
    let f = fixture();
    committed(&f);
    let blocked = f.course.dir().join("packages/P01/tailoring.json");
    std::fs::create_dir_all(&blocked).expect("block tailoring.json with a folder");
    let runs = OnFirstUse::new(|| Ok(Runs::new(FakeLab::default())));
    assert_eq!(
        run_with(&f, &working_agents(&f), &runs).expect("the loop ends"),
        Outcome::Delivered(1)
    );
    let package = Package::open(&f.course, &f.id).expect("open P01");
    assert!(package.read("delivered/v1/theory.md").is_some());
}

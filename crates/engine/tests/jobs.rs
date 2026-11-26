//! Agent jobs that wait, go stale, come back refused or can't be posted, each handled as the error table says.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::path::PathBuf;
use std::time::Duration;

use agents::{AgentError, AgentSettings, Agents, JobState};
use course::{Course, PackageId};
use engine::{Clock, Context, OnFirstUse, Outcome, run_package};
use package::{Package, PauseKind};
use runs::Runs;
use testkit::{FakeClock, FakeDesk, FakeLab, TempDir};

const JOB_MINUTES: u64 = 30;
const POLL_SECONDS: u64 = 5;

struct Fixture {
    _dir: TempDir,
    desk_dir: TempDir,
    course: Course,
    id: PackageId,
    desk: FakeDesk,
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
        desk: FakeDesk::default(),
        clock: FakeClock::at(1_000),
    }
}

fn run(f: &Fixture) -> Outcome {
    let desk = f.desk.clone();
    let desk_dir = f.desk_dir.path().to_path_buf();
    let agents = OnFirstUse::new(move || {
        Ok(Agents::new(
            desk.clone(),
            AgentSettings {
                desk_dir: desk_dir.clone(),
                job_minutes: JOB_MINUTES,
                poll_every: Duration::from_secs(POLL_SECONDS),
            },
        ))
    });
    let runs = OnFirstUse::new(|| Ok(Runs::new(FakeLab::default())));
    let ctx = Context {
        course: &f.course,
        agents: &agents,
        runs: &runs,
        clock: &f.clock,
        tailor_minutes: 60,
    };
    run_package(&ctx, &f.id).expect("the loop ends")
}

fn count(roles: &[String], role: &str) -> usize {
    roles.iter().filter(|r| *r == role).count()
}

fn pause_kind(f: &Fixture) -> Option<PauseKind> {
    Package::open(&f.course, &f.id)
        .expect("open P01")
        .pause_record()
        .map(|p| p.kind)
}

#[test]
fn a_job_nobody_takes_for_hours_loses_no_step() {
    let f = fixture();
    let hours = 3 * 3600 / POLL_SECONDS;
    f.desk.delay(
        "write-theory",
        vec![JobState::Waiting; usize::try_from(hours).expect("a count")],
    );
    assert_eq!(run(&f), Outcome::Delivered(1));
    assert!(f.clock.now_unix() >= 1_000 + 3 * 3600, "it waited hours");
    let roles = f.desk.roles();
    for role in ["write-code", "write-theory", "write-practical", "review"] {
        assert_eq!(count(&roles, role), 1, "{role} ran once");
    }
}

#[test]
fn a_taken_job_unanswered_is_posted_fresh_and_no_step_is_lost() {
    let f = fixture();
    let polls = usize::try_from(JOB_MINUTES * 60 / POLL_SECONDS + 10).expect("a count");
    f.desk.delay(
        "write-theory",
        vec![JobState::Taken { since_unix: 1_000 }; polls],
    );
    assert_eq!(run(&f), Outcome::Delivered(1));
    let theory: Vec<String> = f
        .desk
        .job_ids()
        .into_iter()
        .filter(|id| id.contains("write-theory"))
        .collect();
    assert_eq!(theory.len(), 2, "closed as stale and posted fresh");
    assert!(theory[0].ends_with("-a1") && theory[1].ends_with("-a2"));
    assert_eq!(
        count(&f.desk.roles(), "write-code"),
        1,
        "the code step stayed done"
    );
}

#[test]
fn a_reply_refused_twice_is_posted_fresh() {
    let f = fixture();
    f.desk.delay("write-theory", vec![JobState::RefusedTwice]);
    assert_eq!(run(&f), Outcome::Delivered(1));
    assert_eq!(count(&f.desk.roles(), "write-theory"), 2);
}

#[test]
fn refused_twice_again_is_an_engine_fault_pause() {
    let f = fixture();
    f.desk.delay("write-theory", vec![JobState::RefusedTwice]);
    f.desk.delay("write-theory", vec![JobState::RefusedTwice]);
    assert_eq!(run(&f), Outcome::Paused);
    assert_eq!(pause_kind(&f), Some(PauseKind::EngineFault));
    let package = Package::open(&f.course, &f.id).expect("open P01");
    assert_eq!(
        package.pause_record().map(|p| p.action),
        Some("WriteDocument(\"theory\")".to_string()),
        "only that step paused"
    );
    assert!(package.read("drafts/theory.md").is_none());
    assert!(
        package.read("brief.json").is_some(),
        "earlier steps stay done"
    );
}

#[test]
fn a_leak_is_an_engine_fault_pause() {
    let f = fixture();
    f.desk.fail_next_post(AgentError::LeakFound {
        job_id: "P01-v1-0002-write-code-a1".to_string(),
        input: "brief.json".to_string(),
    });
    assert_eq!(run(&f), Outcome::Paused);
    assert_eq!(pause_kind(&f), Some(PauseKind::EngineFault));
    assert!(f.desk.roles().is_empty(), "nothing was posted");
}

#[test]
fn a_missing_private_folder_pauses_until_it_returns() {
    let f = fixture();
    f.desk.fail_next_post(AgentError::PrivateCorpusMissing {
        path: PathBuf::from("/private/accepted"),
    });
    assert_eq!(run(&f), Outcome::Paused);
    assert_eq!(pause_kind(&f), Some(PauseKind::Automatic));
    f.clock
        .sleep(Duration::from_secs(package::AUTOMATIC_WAIT_SECONDS));
    assert_eq!(
        run(&f),
        Outcome::Delivered(1),
        "the pause wakes by itself once the folder is back"
    );
}

#[test]
fn an_engine_fault_pause_retries_after_ten_minutes() {
    let f = fixture();
    f.desk.delay("write-theory", vec![JobState::RefusedTwice]);
    f.desk.delay("write-theory", vec![JobState::RefusedTwice]);
    assert_eq!(run(&f), Outcome::Paused);
    f.clock.sleep(Duration::from_secs(9 * 60));
    assert_eq!(run(&f), Outcome::Paused, "not yet");
    f.clock.sleep(Duration::from_secs(60));
    assert_eq!(run(&f), Outcome::Delivered(1));
}

/// Plants a job folder as a window that took the job and saw it closed would leave it.
fn plant_ended_job(f: &Fixture, job_id: &str) {
    let folder = f.course.dir().join("packages/P01/sessions").join(job_id);
    std::fs::create_dir_all(&folder).expect("a job folder");
    let ticket = agents::JobTicket {
        job_id: job_id.to_string(),
        package: "P01".to_string(),
        role: "write-code".to_string(),
        staging_folder: f.desk_dir.path().join("staged"),
        brief_path: f.desk_dir.path().join("staged/brief.md"),
        reply_schema_path: None,
        continue_helper: None,
        posted_unix: 900,
    };
    let write = |name: &str, value: serde_json::Value| {
        std::fs::write(folder.join(name), value.to_string()).expect("a desk file");
    };
    write("job.json", serde_json::to_value(&ticket).expect("a ticket"));
    write(
        "lease.json",
        serde_json::json!({"window": "window-1", "tool": "claude-code", "taken_unix": 950}),
    );
    write(
        "closed.json",
        serde_json::json!({"why": "no reply in time"}),
    );
}

#[test]
fn every_ended_job_a_window_took_gets_its_usage_entries() {
    let f = fixture();
    let job_id = "P01-v1-0001-write-code-a1";
    plant_ended_job(&f, job_id);
    assert_eq!(run(&f), Outcome::Delivered(1));
    let ledger = Package::open(&f.course, &f.id)
        .expect("open P01")
        .usage_ledger();
    let mine: Vec<_> = ledger
        .entries
        .iter()
        .filter(|e| e.session_id == job_id)
        .map(|e| (e.whose, e.tool.as_str(), e.taken_unix, e.state))
        .collect();
    assert_eq!(
        mine,
        [
            (
                package::Whose::Helper,
                "claude-code",
                950,
                package::UsageState::Unknown
            ),
            (
                package::Whose::Window,
                "claude-code",
                950,
                package::UsageState::Unknown
            ),
        ],
        "a stale attempt counts too; this tool's logs aren't read yet"
    );
}

#[test]
fn recording_usage_never_moves_the_step_a_restarted_job_is_named_from() {
    let f = fixture();
    let mut package = Package::open(&f.course, &f.id).expect("open P01");
    package
        .apply(package::StepOutcome::Planned {
            brief: b"{}".to_vec(),
        })
        .expect("plan");
    let step = package.state().step;
    plant_ended_job(&f, "P01-v1-0001-write-code-a1");
    run(&f);
    assert_eq!(
        f.desk.job_ids().first().map(String::as_str),
        Some(format!("P01-v1-{:04}-write-code-a1", step + 1).as_str()),
        "the first job after a restart is named from the state it opened with"
    );
}

fn usage_entries(f: &Fixture, job_id: &str) -> usize {
    Package::open(&f.course, &f.id)
        .expect("open P01")
        .usage_ledger()
        .entries
        .iter()
        .filter(|e| e.session_id == job_id)
        .count()
}

#[test]
fn a_paused_package_still_records_its_jobs_usage() {
    let f = fixture();
    f.desk.delay("write-theory", vec![JobState::RefusedTwice]);
    f.desk.delay("write-theory", vec![JobState::RefusedTwice]);
    assert_eq!(run(&f), Outcome::Paused);
    let job_id = "P01-v1-0009-write-code-a1";
    plant_ended_job(&f, job_id);
    let step = Package::open(&f.course, &f.id)
        .expect("open P01")
        .work_step();
    assert_eq!(run(&f), Outcome::Paused);
    assert_eq!(
        usage_entries(&f, job_id),
        2,
        "helper and window, while paused"
    );
    assert_eq!(
        Package::open(&f.course, &f.id)
            .expect("open P01")
            .work_step(),
        step,
        "recording usage never moves the step job ids are made from"
    );
}

#[test]
fn a_delivered_package_still_records_its_jobs_usage() {
    let f = fixture();
    assert_eq!(run(&f), Outcome::Delivered(1));
    let job_id = "P01-v1-0009-write-code-a1";
    plant_ended_job(&f, job_id);
    assert_eq!(run(&f), Outcome::Delivered(1));
    assert_eq!(usage_entries(&f, job_id), 2);
}

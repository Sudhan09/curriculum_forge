//! A job desk that keeps what every posted job was given, and the fixture course the engine tests run.
#![allow(
    dead_code,
    clippy::expect_used,
    reason = "shared by several test files"
)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use agents::{AgentError, AgentSettings, Agents, JobDesk, JobState, JobTicket};
use course::{Course, PackageId};
use engine::{Context, OnFirstUse, Outcome, run_package};
use package::Package;
use runs::Runs;
use testkit::{FakeClock, FakeDesk, FakeLab, TempDir};

/// One posted job: its ticket, input copies and brief, read when it was posted.
#[derive(Clone, Debug)]
pub struct Posted {
    pub ticket: JobTicket,
    pub inputs: BTreeMap<String, String>,
    /// The brief the job's helper reads.
    pub brief: String,
}

/// A FakeDesk that keeps every posted job's inputs, read from its staging folder before the step deletes it.
#[derive(Clone, Default)]
pub struct Watching {
    pub desk: FakeDesk,
    pub seen: Arc<Mutex<Vec<Posted>>>,
}

fn read_all(root: &Path, folder: &Path, out: &mut BTreeMap<String, String>) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            read_all(root, &path, out);
        } else if let (Ok(text), Ok(inside)) = (fs::read_to_string(&path), path.strip_prefix(root))
        {
            out.insert(inside.display().to_string(), text);
        }
    }
}

impl JobDesk for Watching {
    fn post(&self, ticket: &JobTicket) -> Result<(), AgentError> {
        let root = ticket.staging_folder.join("inputs");
        let mut inputs = BTreeMap::new();
        read_all(&root, &root, &mut inputs);
        self.seen.lock().expect("the watch list").push(Posted {
            ticket: ticket.clone(),
            inputs,
            brief: fs::read_to_string(&ticket.brief_path).unwrap_or_default(),
        });
        self.desk.post(ticket)
    }

    fn poll(&self, ticket: &JobTicket) -> Result<JobState, AgentError> {
        self.desk.poll(ticket)
    }

    fn close(&self, ticket: &JobTicket, why: &str) -> Result<JobState, AgentError> {
        self.desk.close(ticket, why)
    }
}

/// The fixture course with P01 asked for, and a watching desk.
pub struct Fixture {
    pub _dir: TempDir,
    pub desk_dir: TempDir,
    pub course: Course,
    pub id: PackageId,
    pub desk: Watching,
}

pub fn fixture() -> Fixture {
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
        desk: Watching::default(),
    }
}

/// Runs the fixture's package to its end with this lab.
pub fn run(f: &Fixture, lab: FakeLab) -> Outcome {
    let desk = f.desk.clone();
    let desk_dir = f.desk_dir.path().to_path_buf();
    let agents = OnFirstUse::new(move || {
        Ok(Agents::new(
            desk.clone(),
            AgentSettings {
                desk_dir: desk_dir.clone(),
                job_minutes: 30,
                poll_every: Duration::from_secs(5),
            },
        ))
    });
    let lab = Mutex::new(Some(lab));
    let runs = OnFirstUse::new(move || {
        let lab = lab
            .lock()
            .ok()
            .and_then(|mut l| l.take())
            .unwrap_or_default();
        Ok(Runs::new(lab))
    });
    let clock = FakeClock::at(1_000);
    let ctx = Context {
        course: &f.course,
        agents: &agents,
        runs: &runs,
        clock: &clock,
        tailor_minutes: 60,
    };
    run_package(&ctx, &f.id).expect("the loop ends")
}

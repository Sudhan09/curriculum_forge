//! The Write step: each writer is resumed with its checks' failures, and a bad recording sends the code back.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicU32;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use agents::{AgentError, AgentSettings, Agents, JobDesk, JobState, JobTicket};
use course::{Course, PackageId};
use engine::{Context, OnFirstUse, Outcome, run_package};
use package::{ConditionStatus, Package};
use runs::Runs;
use serde_json::{Value, json};
use testkit::{FakeClock, FakeDesk, FakeLab, TempDir};

/// One posted job: its ticket and its input copies, read when it was posted.
#[derive(Clone, Debug)]
struct Posted {
    ticket: JobTicket,
    inputs: BTreeMap<String, String>,
}

/// A FakeDesk that keeps every posted job's inputs, read from its staging folder before the step deletes it.
#[derive(Clone, Default)]
struct Watching {
    desk: FakeDesk,
    seen: Arc<Mutex<Vec<Posted>>>,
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

struct Fixture {
    _dir: TempDir,
    desk_dir: TempDir,
    course: Course,
    id: PackageId,
    desk: Watching,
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
        desk: Watching::default(),
    }
}

fn run(f: &Fixture, lab: FakeLab) -> Outcome {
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

/// The canned Theory with one more line.
fn theory(extra: &str) -> BTreeMap<String, Vec<u8>> {
    let (_, files) = testkit::canned("write-theory");
    let mut text = String::from_utf8(files["drafts/theory.md"].clone()).expect("UTF-8");
    text.push_str(extra);
    BTreeMap::from([("drafts/theory.md".to_string(), text.into_bytes())])
}

const DASH: &str = "\nA dash \u{2014} breaks the rule.\n";

fn hand_in_theory(f: &Fixture, files: BTreeMap<String, Vec<u8>>) {
    f.desk.desk.then(
        "write-theory",
        json!({"files": ["drafts/theory.md"]}),
        files,
    );
}

fn jobs(f: &Fixture, role: &str) -> Vec<Posted> {
    f.desk
        .seen
        .lock()
        .expect("the watch list")
        .iter()
        .filter(|p| p.ticket.role == role)
        .cloned()
        .collect()
}

fn conditions(f: &Fixture) -> Vec<package::Condition> {
    Package::open(&f.course, &f.id)
        .expect("open P01")
        .conditions()
}

#[test]
fn a_writer_is_resumed_with_check_failures_at_most_twice() {
    let f = fixture();
    for _ in 0..3 {
        hand_in_theory(&f, theory(DASH));
    }
    let (_, clean) = testkit::canned("write-theory");
    f.desk.desk.then(
        "repair",
        json!({"files": ["drafts/theory.md"], "marks": [{"number": 1, "evidence": "took the dash out"}]}),
        clean,
    );
    assert_eq!(run(&f, FakeLab::default()), Outcome::Delivered(1));
    let theory_jobs = jobs(&f, "write-theory");
    assert_eq!(theory_jobs.len(), 3, "the hand-in and two resumes");
    assert_eq!(theory_jobs[0].ticket.continue_helper, None);
    for pair in theory_jobs.windows(2) {
        assert_eq!(
            pair[1].ticket.continue_helper.as_deref(),
            Some(pair[0].ticket.job_id.as_str()),
            "a resume continues the helper before it"
        );
        assert_ne!(pair[1].ticket.job_id, pair[0].ticket.job_id);
    }
    assert!(!theory_jobs[0].inputs.contains_key("failures.json"));
    for resumed in &theory_jobs[1..] {
        let failures: Value =
            serde_json::from_str(&resumed.inputs["failures.json"]).expect("failures JSON");
        let failures = failures.as_array().expect("a list of failures");
        assert!(
            failures
                .iter()
                .all(|f| f["check"] == "banned" && f["document"] == "theory"),
            "only judging checks' failures on this document: {failures:?}"
        );
        assert!(!failures.is_empty());
        assert!(resumed.inputs["drafts/theory.md"].contains('\u{2014}'));
    }
    let all = conditions(&f);
    let dash = all
        .iter()
        .find(|c| c.finding.source == "banned" && c.finding.document == "theory")
        .expect("what still failed became a condition at Examine");
    assert_eq!(dash.status, ConditionStatus::Closed);
    assert_eq!(
        jobs(&f, "write-practical").len(),
        1,
        "a clean hand-in isn't resumed"
    );
}

#[test]
fn a_resume_that_passes_its_checks_ends_the_writing() {
    let f = fixture();
    hand_in_theory(&f, theory(DASH));
    hand_in_theory(&f, theory(""));
    assert_eq!(run(&f, FakeLab::default()), Outcome::Delivered(1));
    assert_eq!(jobs(&f, "write-theory").len(), 2);
    assert!(conditions(&f).is_empty(), "nothing failed at Examine");
}

#[test]
fn a_bad_recording_sends_the_code_back_to_its_writer() {
    let f = fixture();
    let lab = FakeLab {
        silent: AtomicU32::new(2),
        ..FakeLab::default()
    };
    assert_eq!(run(&f, lab), Outcome::Delivered(1));
    let code_jobs = jobs(&f, "write-code");
    assert_eq!(code_jobs.len(), 2, "the code went back once");
    assert!(!code_jobs[0].inputs.contains_key("failures.json"));
    let again = &code_jobs[1].inputs;
    assert!(
        again.keys().any(|path| path.starts_with("code/")),
        "the code it wrote"
    );
    assert!(
        again["failures.json"].contains("the recorder left no steps"),
        "{}",
        again["failures.json"]
    );
}

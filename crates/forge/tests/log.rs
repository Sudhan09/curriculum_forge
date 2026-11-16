//! The job's log: one JSON line per event in the package's log.jsonl, with hashes and sizes in place of any text.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use agents::{AgentSettings, Agents};
use course::{Course, PackageId};
use engine::{Context, OnFirstUse, Outcome, run_package};
use forge::log::{JsonLines, Sink};
use package::Package;
use runs::Runs;
use serde_json::{Value, json};
use testkit::{FakeClock, FakeDesk, FakeLab, TempDir};

const SECRET_THEORY: &str = "Zebras compile quietly under the violet bridge.";
const SECRET_FINDING: &str = "The marmalade claim in concept one is wrong.";

/// A writer the test can read back.
#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Vec<u8>>>);

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut buffer) = self.0.lock() {
            buffer.extend_from_slice(bytes);
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn no_document_text_reaches_the_log() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let desk_dir = TempDir::new("desk").expect("a desk folder");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    let mut package = Package::open(&course, &id).expect("open P01");
    package.request().expect("the learner asks");
    let first_step = package.state().step;
    drop(package);

    let desk = FakeDesk::default();
    let theory = format!("# Theory\n{SECRET_THEORY}\n");
    desk.then(
        "write-theory",
        json!({"files": ["drafts/theory.md"]}),
        BTreeMap::from([("drafts/theory.md".to_string(), theory.as_bytes().to_vec())]),
    );
    desk.then(
        "review",
        json!({"files": [], "findings": [{"document": "theory", "section": "Concept 1", "rule": "accuracy", "what": SECRET_FINDING, "fix": "fix it", "evidence": SECRET_THEORY}]}),
        BTreeMap::new(),
    );
    desk.then(
        "repair",
        json!({"files": ["drafts/theory.md"], "marks": [{"number": 1, "evidence": SECRET_THEORY}]}),
        BTreeMap::from([(
            "drafts/theory.md".to_string(),
            format!("# Theory\n{SECRET_THEORY} Fixed.\n").into_bytes(),
        )]),
    );
    desk.then(
        "close",
        json!({"files": [], "verdicts": [{"number": 1, "verdict": "fixed", "evidence": SECRET_THEORY}], "findings": []}),
        BTreeMap::new(),
    );
    let desk_dir_path = desk_dir.path().to_path_buf();
    let agents = OnFirstUse::new(move || {
        Ok(Agents::new(
            desk.clone(),
            AgentSettings {
                desk_dir: desk_dir_path.clone(),
                job_minutes: 30,
                poll_every: Duration::from_secs(5),
            },
        ))
    });
    let runs = OnFirstUse::new(|| Ok(Runs::new(FakeLab::default())));
    let clock = FakeClock::at(1_000);
    let ctx = Context {
        course: &course,
        agents: &agents,
        runs: &runs,
        clock: &clock,
        tailor_minutes: 60,
    };
    let fallback = Shared::default();
    let subscriber = JsonLines::new(
        Sink::Packages(
            course.dir().to_path_buf(),
            Mutex::new(Box::new(fallback.clone())),
        ),
        "debug",
    );
    let outcome = tracing::subscriber::with_default(subscriber, || run_package(&ctx, &id))
        .expect("the loop ends");
    assert_eq!(outcome, Outcome::Delivered(1));

    let log = std::fs::read_to_string(course.dir().join("packages/P01/log.jsonl"))
        .expect("the package's log");
    let objective = course
        .week_plan(&id)
        .map(|p| p.objective.text.clone())
        .unwrap_or_default();
    for secret in [SECRET_THEORY, SECRET_FINDING, objective.as_str()] {
        assert!(!secret.is_empty());
        assert!(!log.contains(secret), "the log holds {secret:?}");
    }
    let lines: Vec<Value> = log
        .lines()
        .map(|line| serde_json::from_str(line).expect("each line is JSON"))
        .collect();
    for line in &lines {
        for field in ["time", "level", "event", "module", "package"] {
            assert!(line.get(field).is_some(), "{line} lacks {field}");
        }
    }
    let events = |name: &str| lines.iter().filter(|l| l["event"] == name).count();
    let last_step = Package::open(&course, &id).expect("open P01").state().step;
    assert_eq!(
        u64::try_from(events("step_committed")).expect("a count"),
        last_step - first_step,
        "one line per committed step"
    );
    let posted: Vec<&Value> = lines
        .iter()
        .filter(|l| l["event"] == "job_posted")
        .collect();
    assert!(!posted.is_empty());
    assert!(posted.iter().all(
        |l| l["brief_hash"].as_str().is_some_and(|h| h.len() == 64) && l["session"].is_string()
    ));
    assert!(events("job_answered") >= posted.len());
    assert_eq!(events("version_delivered"), 1);
    assert!(
        lines.iter().any(|l| l["module"] == "agents")
            && lines.iter().any(|l| l["module"] == "engine")
    );
    let stray = fallback.0.lock().map(|b| b.len()).unwrap_or_default();
    assert_eq!(stray, 0, "every line named its package");
}

#[test]
fn the_mcp_sink_writes_json_lines_to_its_stream() {
    let stream = Shared::default();
    let subscriber = JsonLines::new(Sink::Stream(Mutex::new(Box::new(stream.clone()))), "info");
    tracing::subscriber::with_default(subscriber, || {
        tracing::info!(
            event = "job_taken",
            package = "P01",
            session = "P01-v1-0002-write-code-a1"
        );
        tracing::debug!(event = "brief_size", package = "P01");
    });
    let text =
        String::from_utf8(stream.0.lock().map(|b| b.clone()).unwrap_or_default()).expect("UTF-8");
    let lines: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).expect("JSON"))
        .collect();
    assert_eq!(lines.len(), 1, "debug is off at info");
    assert_eq!(lines[0]["event"], "job_taken");
    assert_eq!(lines[0]["level"], "info");
    assert!(
        lines[0]["time"]
            .as_str()
            .is_some_and(|t| t.ends_with('Z') && t.len() == 20)
    );
}

#[test]
fn a_refused_reply_logs_no_text_of_its_own() {
    use agents::{FileDesk, JobDesk, JobTicket};
    const SECRET: &str = "Pelicans audit the lantern ledger at noon";
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let desk_dir = TempDir::new("desk").expect("a desk folder");
    let staging = desk_dir.path().join("P01-v1-0002-write-theory-a1");
    std::fs::create_dir_all(staging.join("out")).expect("a staging folder");
    for name in ["brief.md", "manifest.json"] {
        std::fs::write(staging.join(name), "{}").expect("a staged file");
    }
    let ticket = JobTicket {
        job_id: "P01-v1-0002-write-theory-a1".to_string(),
        package: "P01".to_string(),
        role: "write-theory".to_string(),
        staging_folder: staging.clone(),
        brief_path: staging.join("brief.md"),
        reply_schema_path: None,
        continue_helper: None,
        posted_unix: 1_000,
    };
    FileDesk::new(dir.path()).post(&ticket).expect("post");
    let api = forge::api::Api::new(
        forge::settings::Settings::from_values(&BTreeMap::from([
            (
                "FORGE_COURSE_DIR".to_string(),
                dir.path().to_string_lossy().to_string(),
            ),
            (
                "FORGE_DESK_DIR".to_string(),
                desk_dir.path().to_string_lossy().to_string(),
            ),
        ]))
        .expect("settings"),
    );
    let stream = Shared::default();
    let subscriber = JsonLines::new(Sink::Stream(Mutex::new(Box::new(stream.clone()))), "debug");
    let result = tracing::subscriber::with_default(subscriber, || {
        api.submit_job(
            None,
            &ticket.job_id,
            &json!({"files": [format!("../{SECRET}")]}),
        )
    })
    .expect("a refusal is a result");
    assert_eq!(result.result, "refused");
    let text =
        String::from_utf8(stream.0.lock().map(|b| b.clone()).unwrap_or_default()).expect("UTF-8");
    assert!(text.contains("reply_refused"), "{text}");
    assert!(
        !text.contains("Pelicans"),
        "the log holds the reply's text: {text}"
    );
}

#[test]
fn a_week_past_its_usage_target_is_logged() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let desk_dir = TempDir::new("desk").expect("a desk folder");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    let mut package = Package::open(&course, &id).expect("open P01");
    package.request().expect("the learner asks");
    package
        .record_usage(package::UsageEntry {
            session_id: "P01-v0-0001-write-code-a1".to_string(),
            whose: package::Whose::Window,
            role: "write-code".to_string(),
            tool: "codex".to_string(),
            model: "gpt-6-luna".to_string(),
            input_tokens: package::USAGE_TARGET_TOKENS + 1,
            cached_input_tokens: 0,
            output_tokens: 0,
            taken_unix: 900,
            handed_in_unix: Some(950),
            state: package::UsageState::Known,
        })
        .expect("usage");
    drop(package);
    let desk_dir_path = desk_dir.path().to_path_buf();
    let agents = OnFirstUse::new(move || {
        Ok(Agents::new(
            FakeDesk::default(),
            AgentSettings {
                desk_dir: desk_dir_path.clone(),
                job_minutes: 30,
                poll_every: Duration::from_secs(5),
            },
        ))
    });
    let runs = OnFirstUse::new(|| Ok(Runs::new(FakeLab::default())));
    let clock = FakeClock::at(1_000);
    let ctx = Context {
        course: &course,
        agents: &agents,
        runs: &runs,
        clock: &clock,
        tailor_minutes: 60,
    };
    let fallback = Shared::default();
    let subscriber = JsonLines::new(
        Sink::Packages(course.dir().to_path_buf(), Mutex::new(Box::new(fallback))),
        "info",
    );
    let outcome = tracing::subscriber::with_default(subscriber, || run_package(&ctx, &id))
        .expect("the loop ends");
    assert_eq!(outcome, Outcome::Delivered(1), "usage never stops a week");
    let log =
        std::fs::read_to_string(course.dir().join("packages/P01/log.jsonl")).expect("the log");
    assert_eq!(log.matches("usage_over_target").count(), 1, "flagged once");
}

#[test]
fn a_panic_line_names_its_place_but_never_its_text() {
    let line = forge::log::panic_line("theory says SECRET", "crates/engine/src/lib.rs:12");
    assert!(line.contains("crates/engine/src/lib.rs:12"), "{line}");
    assert!(line.contains("18 bytes"), "{line}");
    assert!(!line.contains("SECRET"), "{line}");
}

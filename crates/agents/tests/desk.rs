//! A job posted to the file desk is taken by a window, answered, and returned to the engine.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::time::Duration;

use agents::{
    AgentJob, AgentRequest, AgentSettings, Agents, FileDesk, JobDesk, Submitted, Taken, Timing,
};
use serde_json::json;

struct Setup {
    course: testkit::TempDir,
    desk: testkit::TempDir,
}

fn setup() -> Setup {
    Setup {
        course: testkit::fixture_course("course-mini").expect("copy the fixture course"),
        desk: testkit::TempDir::new("desk").expect("make a desk folder"),
    }
}

fn request(job: AgentJob) -> AgentRequest {
    AgentRequest {
        package: "P01".to_string(),
        version: 1,
        step: 4,
        job,
        inputs: BTreeMap::from([("code/double.py".to_string(), b"print(2 * 3)\n".to_vec())]),
        line_targets: BTreeMap::new(),
        deadline_unix: None,
        continue_helper: None,
        resume: 0,
        rules: Vec::new(),
    }
}

fn settings(s: &Setup) -> AgentSettings {
    AgentSettings {
        desk_dir: s.desk.path().to_path_buf(),
        job_minutes: 30,
        poll_every: Duration::ZERO,
    }
}

/// Plays the learner's window once: takes the job, writes the theory under out/, and hands in the reply.
fn window_answers(desk: &FileDesk) -> Option<Submitted> {
    let Taken::Job(ticket) = desk
        .take("window-1", "codex", 1_000)
        .expect("next_job works")
    else {
        return None;
    };
    let out = ticket.staging_folder.join("out/drafts");
    fs::create_dir_all(&out).expect("make out/drafts");
    fs::write(out.join("theory.md"), "# Theory\n").expect("write the document");
    Some(
        desk.submit(&ticket.job_id, &json!({"files": ["drafts/theory.md"]}))
            .expect("submit_job works"),
    )
}

#[test]
fn a_posted_job_is_taken_answered_and_returned() {
    let s = setup();
    let agents = Agents::new(FileDesk::new(s.course.path()), settings(&s));
    let window = FileDesk::new(s.course.path());
    let answered = Cell::new(false);
    let sleep = |_: Duration| {
        if !answered.get() {
            assert_eq!(window_answers(&window), Some(Submitted::Accepted));
            answered.set(true);
        }
    };
    let timing = Timing {
        now_unix: &|| 1_000,
        sleep: &sleep,
    };
    let outcome = agents
        .run(&request(AgentJob::WriteDocument("theory")), &timing)
        .expect("the job is answered");
    assert_eq!(outcome.job_id, "P01-v1-0004-write-theory-a1");
    assert_eq!(
        outcome.files.get("drafts/theory.md").map(Vec::as_slice),
        Some(&b"# Theory\n"[..])
    );
    let job_folder = s
        .course
        .path()
        .join("packages/P01/sessions/P01-v1-0004-write-theory-a1");
    assert!(job_folder.join("manifest.json").is_file());
    assert!(
        job_folder.join("output/drafts/theory.md").is_file(),
        "accepted output is kept in the job folder"
    );
    let brief = fs::read_to_string(job_folder.join("brief.md")).expect("the brief");
    assert!(
        brief.starts_with("Job P01-v1-0004-write-theory-a1"),
        "the brief names its job id first"
    );
}

#[test]
fn inputs_are_copied_read_only_and_listed_in_the_manifest() {
    let s = setup();
    let agents = Agents::new(FileDesk::new(s.course.path()), settings(&s));
    let window = FileDesk::new(s.course.path());
    let sleep = |_: Duration| {
        let Taken::Job(ticket) = window.take("w", "codex", 1_000).expect("take") else {
            return;
        };
        let input = ticket.staging_folder.join("inputs/code/double.py");
        assert!(
            fs::metadata(&input)
                .expect("the input copy")
                .permissions()
                .readonly()
        );
        let manifest =
            fs::read_to_string(ticket.staging_folder.join("manifest.json")).expect("the manifest");
        assert!(manifest.contains("code/double.py"));
        let out = ticket.staging_folder.join("out/drafts");
        fs::create_dir_all(&out).expect("out");
        fs::write(out.join("theory.md"), "x").expect("write");
        window
            .submit(&ticket.job_id, &json!({"files": ["drafts/theory.md"]}))
            .expect("submit");
    };
    let timing = Timing {
        now_unix: &|| 1_000,
        sleep: &sleep,
    };
    agents
        .run(&request(AgentJob::WriteDocument("theory")), &timing)
        .expect("answered");
}

#[test]
fn a_helper_cannot_add_a_file_to_its_inputs() {
    let s = setup();
    let agents = Agents::new(FileDesk::new(s.course.path()), settings(&s));
    let window = FileDesk::new(s.course.path());
    let sleep = |_: Duration| {
        let Taken::Job(ticket) = window.take("w", "codex", 1_000).expect("take") else {
            return;
        };
        let inputs = ticket.staging_folder.join("inputs");
        for left_behind in ["code/.venv", ".uv-cache"] {
            assert!(
                fs::create_dir(inputs.join(left_behind)).is_err(),
                "a tool run in inputs/ left {left_behind} behind"
            );
        }
        assert!(fs::write(inputs.join("code/pyvenv.cfg"), "x").is_err());
        let brief = fs::read_to_string(&ticket.brief_path).expect("the brief");
        assert!(brief.contains("Never run the code"), "{brief}");
        let out = ticket.staging_folder.join("out/drafts");
        fs::create_dir_all(&out).expect("out");
        fs::write(out.join("theory.md"), "x").expect("write");
        let handed_in = window.submit(&ticket.job_id, &json!({"files": ["drafts/theory.md"]}));
        assert_eq!(handed_in.expect("submit"), Submitted::Accepted);
    };
    let timing = Timing {
        now_unix: &|| 1_000,
        sleep: &sleep,
    };
    let done = agents
        .run(&request(AgentJob::WriteDocument("theory")), &timing)
        .expect("answered");
    let folder = s.desk.path().join(&done.job_id);
    assert!(folder.join("inputs/code/double.py").is_file());
    agents.finish(&done);
    assert!(!folder.exists(), "forge deletes the locked staging folder");
}

#[test]
fn a_refused_reply_names_the_item_that_does_not_fit() {
    let finding = |evidence: Option<&str>| {
        let mut item = json!({"document": "theory", "section": "Concept 1", "rule": "tone", "what": "w", "fix": "f"});
        if let Some(evidence) = evidence {
            item["evidence"] = json!(evidence);
        }
        item
    };
    let reply = json!({"files": [], "findings": [finding(Some("e")), finding(None)]});
    let error = agents::reply::check(AgentJob::Review, &reply).expect_err("no evidence");
    assert!(error.contains("findings[1]"), "{error}");
    assert!(error.contains("evidence"), "{error}");
    let mark = json!({"files": [], "marks": [{"number": "one", "evidence": "e"}]});
    let error = agents::reply::check(AgentJob::Repair, &mark).expect_err("a number in words");
    assert!(error.contains("marks[0]"), "{error}");
}

#[test]
fn a_reply_of_the_wrong_shape_is_refused_with_its_error() {
    let s = setup();
    let desk = FileDesk::new(s.course.path());
    let ticket = prepare_and_post(&s);
    let Taken::Job(_) = desk.take("w", "codex", 1_000).expect("take") else {
        panic!("no job to take")
    };
    match desk
        .submit(&ticket, &json!({"text": "no files list"}))
        .expect("submit")
    {
        Submitted::Refused(error) => {
            assert!(
                error.contains("doesn't fit its schema") && error.contains("text"),
                "{error}"
            );
        }
        other => panic!("a wrong shape was {other:?}"),
    }
    match desk
        .submit(&ticket, &json!({"files": ["../escape.md"]}))
        .expect("submit")
    {
        Submitted::Refused(error) => assert!(error.contains("not a plain package path")),
        other => panic!("an escaping path was {other:?}"),
    }
    assert_eq!(
        desk.submit(&ticket, &json!({"files": []})).expect("submit"),
        Submitted::Stale,
        "two refusals close it"
    );
}

#[test]
fn a_reply_listing_out_paths_is_told_the_package_path() {
    let s = setup();
    let desk = FileDesk::new(s.course.path());
    let job_id = prepare_and_post(&s);
    let ticket = posted_ticket(&s, &job_id);
    desk.take("w", "codex", 1_000).expect("take");
    let out = ticket.staging_folder.join("out/drafts");
    fs::create_dir_all(&out).expect("out/drafts");
    fs::write(out.join("theory.md"), "# Theory\n").expect("write");
    match desk
        .submit(&job_id, &json!({"files": ["out/drafts/theory.md"]}))
        .expect("submit")
    {
        Submitted::Refused(error) => {
            assert!(error.contains("list it as drafts/theory.md"), "{error}")
        }
        other => panic!("an out/ path was {other:?}"),
    }
}

#[test]
fn a_closed_job_refuses_a_late_reply_and_an_unknown_job_is_named() {
    let s = setup();
    let desk = FileDesk::new(s.course.path());
    let job_id = prepare_and_post(&s);
    let ticket = posted_ticket(&s, &job_id);
    desk.close(&ticket, "no reply in time").expect("close");
    assert_eq!(
        desk.submit(&job_id, &json!({"files": []})).expect("submit"),
        Submitted::Stale
    );
    assert_eq!(
        desk.submit("P01-v1-9999-review-a1", &json!({"files": []}))
            .expect("submit"),
        Submitted::UnknownJob
    );
    assert_eq!(desk.take("w", "codex", 1_000).expect("take"), Taken::Wait);
}

/// Posts one theory job that nobody answers before its deadline, then reopens it for the test.
fn prepare_and_post(s: &Setup) -> String {
    let agents = Agents::new(FileDesk::new(s.course.path()), settings(s));
    let first = Cell::new(true);
    let sleep = |_: Duration| first.set(false);
    let now = || if first.get() { 1_000 } else { 1_000 + 31 * 60 };
    let timing = Timing {
        now_unix: &now,
        sleep: &sleep,
    };
    let mut request = request(AgentJob::WriteDocument("theory"));
    request.deadline_unix = Some(1_001);
    let error = agents
        .run(&request, &timing)
        .expect_err("nobody answers before the deadline");
    assert!(error.to_string().contains("deadline"));
    let job_id = "P01-v1-0004-write-theory-a1".to_string();
    let folder = s.course.path().join("packages/P01/sessions").join(&job_id);
    fs::remove_file(folder.join("closed.json")).expect("reopen the job for this test");
    job_id
}

fn posted_ticket(s: &Setup, job_id: &str) -> agents::JobTicket {
    let path = s
        .course
        .path()
        .join("packages/P01/sessions")
        .join(job_id)
        .join("job.json");
    serde_json::from_slice(&fs::read(path).expect("job.json")).expect("a ticket")
}

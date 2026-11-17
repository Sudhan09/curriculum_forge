//! The job desk's full rules: leases, resends, refusals, changed inputs, late replies, races and restarts.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use agents::{
    AgentJob, AgentRequest, AgentSettings, Agents, FileDesk, JobDesk, JobState, JobTicket,
    Submitted, Taken, Timing,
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

fn request() -> AgentRequest {
    AgentRequest {
        package: "P01".to_string(),
        version: 1,
        step: 4,
        job: AgentJob::WriteDocument("theory"),
        inputs: BTreeMap::from([("code/double.py".to_string(), b"print(2 * 3)\n".to_vec())]),
        line_targets: BTreeMap::new(),
        deadline_unix: None,
        continue_helper: None,
        resume: 0,
        rules: Vec::new(),
    }
}

fn agents(s: &Setup) -> Agents<FileDesk> {
    Agents::new(
        FileDesk::new(s.course.path()),
        AgentSettings {
            desk_dir: s.desk.path().to_path_buf(),
            job_minutes: 30,
            poll_every: Duration::ZERO,
        },
    )
}

/// Posts the request's first job and stops the engine before anyone answers, as a crash would.
fn posted(s: &Setup, request: &AgentRequest) -> JobTicket {
    let stop = Cell::new(false);
    let sleep = |_: Duration| stop.set(true);
    let now = || if stop.get() { 10_000 } else { 1_000 };
    let mut once = request.clone();
    once.deadline_unix = Some(5_000);
    let _stopped = agents(s).run(
        &once,
        &Timing {
            now_unix: &now,
            sleep: &sleep,
        },
    );
    let folder = s
        .course
        .path()
        .join("packages/P01/sessions")
        .join(agents::job_id(request, 1));
    fs::remove_file(folder.join("closed.json")).expect("reopen it as a crash leaves it");
    serde_json::from_slice(&fs::read(folder.join("job.json")).expect("job.json")).expect("a ticket")
}

/// The window's helper writes its theory under out/.
fn write_theory(ticket: &JobTicket, text: &str) {
    let out = ticket.staging_folder.join("out/drafts");
    fs::create_dir_all(&out).expect("out/drafts");
    fs::write(out.join("theory.md"), text).expect("write");
}

fn theory_reply() -> serde_json::Value {
    json!({"files": ["drafts/theory.md"]})
}

#[test]
fn a_late_reply_is_stale() {
    let s = setup();
    let window = FileDesk::new(s.course.path());
    let now = Cell::new(1_000);
    let late = Cell::new(None);
    let sleep = |_: Duration| {
        now.set(now.get() + 60);
        match window.take("window-1", "codex", now.get()).expect("take") {
            Taken::Job(ticket) if ticket.job_id.ends_with("-a1") && now.get() > 1_000 + 31 * 60 => {
                write_theory(&ticket, "# Theory\nlate\n");
                late.set(Some(
                    window
                        .submit(&ticket.job_id, &theory_reply())
                        .expect("submit"),
                ));
            }
            Taken::Job(ticket) if ticket.job_id.ends_with("-a2") => {
                write_theory(&ticket, "# Theory\non time\n");
                window
                    .submit(&ticket.job_id, &theory_reply())
                    .expect("submit");
            }
            _ => {}
        }
    };
    let timing = Timing {
        now_unix: &|| now.get(),
        sleep: &sleep,
    };
    let outcome = agents(&s)
        .run(&request(), &timing)
        .expect("the fresh job is answered");
    assert_eq!(outcome.job_id, "P01-v1-0004-write-theory-a2");
    let first = posted_folder(&s, "P01-v1-0004-write-theory-a1");
    assert!(
        first.join("closed.json").is_file(),
        "the untouched job was closed"
    );
    let ticket: JobTicket =
        serde_json::from_slice(&fs::read(first.join("job.json")).expect("job.json"))
            .expect("ticket");
    write_theory(&ticket, "# Theory\nlate\n");
    assert_eq!(
        window
            .submit(&ticket.job_id, &theory_reply())
            .expect("submit"),
        Submitted::Stale
    );
    assert_ne!(late.take(), Some(Submitted::Accepted));
}

fn posted_folder(s: &Setup, job_id: &str) -> std::path::PathBuf {
    s.course.path().join("packages/P01/sessions").join(job_id)
}

#[test]
fn a_repeated_take_returns_the_lease_and_records_the_tool() {
    let s = setup();
    let ticket = posted(&s, &request());
    let window = FileDesk::new(s.course.path());
    let first = window.take("window-1", "codex", 1_000).expect("take");
    assert_eq!(first, Taken::Job(ticket.clone()));
    assert_eq!(
        window.take("window-1", "codex", 1_005).expect("take"),
        first
    );
    assert_eq!(
        window.take("window-2", "claude-code", 1_010).expect("take"),
        Taken::Wait
    );
    let lease: serde_json::Value = serde_json::from_slice(
        &fs::read(posted_folder(&s, &ticket.job_id).join("lease.json")).expect("lease"),
    )
    .expect("JSON");
    assert_eq!(lease["tool"], "codex");
    assert_eq!(lease["taken_unix"], 1_000, "the lease is not renewed");
}

#[test]
fn the_same_reply_twice_counts_once_and_a_corrected_one_is_the_next_try() {
    let s = setup();
    let ticket = posted(&s, &request());
    let window = FileDesk::new(s.course.path());
    window.take("window-1", "codex", 1_000).expect("take");
    let wrong = json!({"files": ["drafts/theory.md"], "notes": "extra"});
    let first = window.submit(&ticket.job_id, &wrong).expect("submit");
    assert!(matches!(first, Submitted::Refused(_)));
    assert_eq!(
        window.submit(&ticket.job_id, &wrong).expect("submit"),
        first,
        "not counted again"
    );
    write_theory(&ticket, "# Theory\n");
    assert_eq!(
        window
            .submit(&ticket.job_id, &theory_reply())
            .expect("submit"),
        Submitted::Accepted,
        "the corrected reply is judged as the second try"
    );
    assert_eq!(
        window
            .submit(&ticket.job_id, &theory_reply())
            .expect("submit"),
        Submitted::Accepted,
        "the same bytes again keep their result"
    );
    assert_eq!(
        window
            .submit(&ticket.job_id, &json!({"files": []}))
            .expect("submit"),
        Submitted::Stale,
        "a different reply after acceptance changes nothing"
    );
}

/// The refusal a fresh job's first reply gets after the helper does something to its staging folder.
fn refusal_after(meddle: impl Fn(&JobTicket)) -> String {
    let s = setup();
    let ticket = posted(&s, &request());
    let window = FileDesk::new(s.course.path());
    window.take("window-1", "codex", 1_000).expect("take");
    meddle(&ticket);
    write_theory(&ticket, "# Theory\n");
    match window
        .submit(&ticket.job_id, &theory_reply())
        .expect("submit")
    {
        Submitted::Refused(why) => why,
        other => panic!("the reply was {other:?}"),
    }
}

/// Unlocks a job's input folders, as a helper that breaks the rule, or a test that deletes them, would.
fn unlock_inputs(ticket: &JobTicket) {
    use std::os::unix::fs::PermissionsExt;
    for folder in ["inputs", "inputs/code"] {
        let path = ticket.staging_folder.join(folder);
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("unlock the folder");
    }
}

#[test]
fn a_reply_whose_input_copies_changed_is_refused() {
    let changed = refusal_after(|ticket| {
        let input = ticket.staging_folder.join("inputs/code/double.py");
        let mut permissions = fs::metadata(&input).expect("the input").permissions();
        #[allow(
            clippy::permissions_set_readonly_false,
            reason = "a helper breaking the rule"
        )]
        permissions.set_readonly(false);
        fs::set_permissions(&input, permissions).expect("unlock it");
        fs::write(&input, "print(7)\n").expect("change it");
    });
    assert!(changed.contains("inputs/code/double.py"), "{changed}");
    let added = refusal_after(|ticket| {
        unlock_inputs(ticket);
        fs::write(ticket.staging_folder.join("inputs/notes.md"), "mine").expect("add one");
    });
    assert!(added.contains("inputs/notes.md"), "{added}");
}

#[test]
fn submit_and_expiry_race_in_both_orders() {
    let s = setup();
    let ticket = posted(&s, &request());
    let window = FileDesk::new(s.course.path());
    window.take("window-1", "codex", 1_000).expect("take");
    write_theory(&ticket, "# Theory\n");
    assert_eq!(
        window
            .submit(&ticket.job_id, &theory_reply())
            .expect("submit"),
        Submitted::Accepted
    );
    assert!(
        matches!(
            window.close(&ticket, "no reply in time").expect("close"),
            JobState::Replied { .. }
        ),
        "a reply accepted first wins"
    );

    let s = setup();
    let ticket = posted(&s, &request());
    window_closes_first(&s, &ticket);
}

fn window_closes_first(s: &Setup, ticket: &JobTicket) {
    let window = FileDesk::new(s.course.path());
    window.take("window-1", "codex", 1_000).expect("take");
    assert_eq!(
        window.close(ticket, "no reply in time").expect("close"),
        JobState::Closed
    );
    write_theory(ticket, "# Theory\n");
    assert_eq!(
        window
            .submit(&ticket.job_id, &theory_reply())
            .expect("submit"),
        Submitted::Stale,
        "stale stays final"
    );
}

#[test]
fn an_accepted_reply_survives_a_restart_until_the_step_commits() {
    let s = setup();
    let ticket = posted(&s, &request());
    let window = FileDesk::new(s.course.path());
    window.take("window-1", "codex", 1_000).expect("take");
    write_theory(&ticket, "# Theory\nkept\n");
    window
        .submit(&ticket.job_id, &theory_reply())
        .expect("submit");
    unlock_inputs(&ticket);
    fs::remove_dir_all(&ticket.staging_folder).expect("the staging copy is gone");
    let timing = Timing {
        now_unix: &|| 2_000,
        sleep: &|_| panic!("a restarted engine never waits for a kept reply"),
    };
    let outcome = agents(&s).run(&request(), &timing).expect("the kept reply");
    assert_eq!(outcome.job_id, ticket.job_id);
    assert_eq!(
        outcome.files.get("drafts/theory.md").map(Vec::as_slice),
        Some(&b"# Theory\nkept\n"[..])
    );
}

#[test]
fn a_restart_closes_an_open_job_and_posts_the_next_attempt() {
    let s = setup();
    let first = posted(&s, &request());
    let window = FileDesk::new(s.course.path());
    window.take("window-1", "codex", 1_000).expect("take");
    let sleep = |_: Duration| {
        if let Taken::Job(ticket) = window.take("window-2", "codex", 2_000).expect("take") {
            write_theory(&ticket, "# Theory\n");
            window
                .submit(&ticket.job_id, &theory_reply())
                .expect("submit");
        }
    };
    let timing = Timing {
        now_unix: &|| 2_000,
        sleep: &sleep,
    };
    let outcome = agents(&s).run(&request(), &timing).expect("answered");
    assert_eq!(outcome.job_id, "P01-v1-0004-write-theory-a2");
    write_theory(&first, "# Theory\n");
    assert_eq!(
        window
            .submit(&first.job_id, &theory_reply())
            .expect("submit"),
        Submitted::Stale,
        "the job open at the restart was closed"
    );
}

#[test]
fn continue_helper_names_the_earlier_job_on_the_ticket() {
    let s = setup();
    let mut closure = request();
    closure.job = AgentJob::Close;
    closure.continue_helper = Some("P01-v1-0003-review-a1".to_string());
    let ticket = posted(&s, &closure);
    assert_eq!(
        ticket.continue_helper.as_deref(),
        Some("P01-v1-0003-review-a1")
    );
}

#[test]
fn a_resume_has_its_own_job_id_and_asks_for_the_failures_fixed() {
    let s = setup();
    let first = posted(&s, &request());
    let mut resume = request();
    resume.resume = 1;
    resume.continue_helper = Some(first.job_id.clone());
    resume
        .inputs
        .insert("failures.json".to_string(), b"[]".to_vec());
    let ticket = posted(&s, &resume);
    assert_eq!(first.job_id, "P01-v1-0004-write-theory-a1");
    assert_eq!(ticket.job_id, "P01-v1-0004-write-theory-r1-a1");
    assert_eq!(ticket.continue_helper, Some(first.job_id));
    let brief = fs::read_to_string(&ticket.brief_path).expect("the brief");
    assert!(brief.contains("## Fix your earlier hand-in"), "{brief}");
    let fresh = fs::read_to_string(&first.brief_path).expect("the first brief");
    assert!(!fresh.contains("## Fix your earlier hand-in"));
}

#[test]
fn putting_a_changed_input_back_lets_the_same_reply_be_judged_again() {
    let s = setup();
    let ticket = posted(&s, &request());
    let window = FileDesk::new(s.course.path());
    window.take("window-1", "codex", 1_000).expect("take");
    let input = ticket.staging_folder.join("inputs/code/double.py");
    let mut permissions = fs::metadata(&input).expect("the input").permissions();
    #[allow(
        clippy::permissions_set_readonly_false,
        reason = "a helper breaking the rule"
    )]
    permissions.set_readonly(false);
    fs::set_permissions(&input, permissions).expect("unlock it");
    fs::write(&input, "print(7)\n").expect("change it");
    write_theory(&ticket, "# Theory\n");
    let refused = window
        .submit(&ticket.job_id, &theory_reply())
        .expect("submit");
    assert!(matches!(refused, Submitted::Refused(_)));
    fs::write(&input, "print(2 * 3)\n").expect("put it back");
    assert_eq!(
        window
            .submit(&ticket.job_id, &theory_reply())
            .expect("submit"),
        Submitted::Accepted,
        "the fixed staging folder is judged as the next try"
    );
}

#[test]
fn a_restart_keeps_count_of_jobs_refused_twice() {
    let s = setup();
    let window = FileDesk::new(s.course.path());
    let n = Cell::new(0);
    let refuse = |_: Duration| {
        if let Taken::Job(ticket) = window.take("window-1", "codex", 1_000).expect("take") {
            n.set(n.get() + 1);
            let wrong =
                json!({"files": ["drafts/theory.md"], "notes": format!("extra {}", n.get())});
            window.submit(&ticket.job_id, &wrong).expect("submit");
        }
    };
    let first = agents(&s).run(
        &request(),
        &Timing {
            now_unix: &|| 1_000,
            sleep: &refuse,
        },
    );
    assert!(matches!(first, Err(agents::AgentError::WrongShape { .. })));
    let timing = Timing {
        now_unix: &|| 2_000,
        sleep: &|_| panic!("no third job is posted"),
    };
    match agents(&s).run(&request(), &timing) {
        Err(agents::AgentError::WrongShape { job_id }) => {
            assert_eq!(job_id, "P01-v1-0004-write-theory-a2");
        }
        other => panic!("expected WrongShape, got {other:?}"),
    }
}

#[test]
fn a_pipe_in_the_staging_folder_never_blocks_a_reply() {
    let s = setup();
    let ticket = posted(&s, &request());
    let window = FileDesk::new(s.course.path());
    window.take("window-1", "codex", 1_000).expect("take");
    write_theory(&ticket, "# Theory\n");
    let pipe = ticket.staging_folder.join("out/stuck");
    let made = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .expect("mkfifo runs");
    assert!(made.success());
    assert_eq!(
        window
            .submit(&ticket.job_id, &theory_reply())
            .expect("submit"),
        Submitted::Accepted,
        "an unlisted pipe is never opened"
    );
}

/// Makes a pipe at a path, as mkfifo does.
fn make_pipe(path: &std::path::Path) {
    let name = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).expect("a path");
    // SAFETY: name is a valid NUL-ended path that outlives the call.
    let made = unsafe { libc::mkfifo(name.as_ptr(), 0o644) };
    assert_eq!(made, 0, "mkfifo");
}

#[test]
fn a_pipe_swapped_in_while_handing_in_never_blocks() {
    let s = setup();
    for round in 0..30_u64 {
        let mut job = request();
        job.step = 100 + round;
        let ticket = posted(&s, &job);
        let window = FileDesk::new(s.course.path());
        window
            .take(&format!("window-{round}"), "codex", 1_000)
            .expect("take");
        write_theory(&ticket, "# Theory\n");
        let target = ticket.staging_folder.join("out/drafts/theory.md");
        let stop = Arc::new(AtomicBool::new(false));
        let swapper = {
            let (stop, target) = (Arc::clone(&stop), target.clone());
            std::thread::spawn(move || {
                let (pipe, plain) = (
                    target.with_extension("pipe"),
                    target.with_extension("plain"),
                );
                while !stop.load(Ordering::Relaxed) {
                    make_pipe(&pipe);
                    fs::rename(&pipe, &target).expect("swap a pipe in");
                    fs::write(&plain, "# Theory\n").expect("a plain file");
                    fs::rename(&plain, &target).expect("swap the file back");
                }
            })
        };
        let (sent, got) = std::sync::mpsc::channel();
        let (course, job_id) = (s.course.path().to_path_buf(), ticket.job_id.clone());
        std::thread::spawn(move || {
            let submitted = FileDesk::new(&course).submit(&job_id, &theory_reply());
            let _ended = sent.send(submitted.is_ok());
        });
        let answered = got.recv_timeout(Duration::from_secs(10));
        stop.store(true, Ordering::Relaxed);
        swapper.join().expect("the swapper ends");
        assert!(
            answered.is_ok(),
            "round {round}: the hand-in hung on a pipe swapped in after its check"
        );
    }
}

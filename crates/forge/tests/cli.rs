//! The command line: settings are checked at start, and start-package hands off to a background job.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use std::thread;
use std::time::{Duration, Instant};

use course::{Course, PackageId};
use files::CourseLock;
use package::{CommitStage, Package};
use serde_json::Value;

fn forge(config: &Path, desk: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_forge"));
    command
        .args(args)
        .env("XDG_CONFIG_HOME", config)
        .env("FORGE_DESK_DIR", desk);
    for name in [
        "FORGE_COURSE_DIR",
        "FORGE_JOB_MINUTES",
        "FORGE_CONTAINER_TOOL",
        "FORGE_LOG_LEVEL",
        "FORGE_PRIVATE_DIR",
    ] {
        command.env_remove(name);
    }
    for (name, value) in env {
        command.env(name, value);
    }
    command.output().expect("forge runs")
}

struct Setup {
    course: testkit::TempDir,
    config: testkit::TempDir,
    desk: testkit::TempDir,
}

fn setup() -> Setup {
    Setup {
        course: testkit::fixture_course("course-mini").expect("copy the fixture course"),
        config: testkit::TempDir::new("config").expect("a config folder"),
        desk: testkit::TempDir::new("desk").expect("a desk folder"),
    }
}

fn status(s: &Setup) -> Value {
    let course = s.course.path().to_string_lossy().to_string();
    let out = forge(
        s.config.path(),
        s.desk.path(),
        &["package-status", "P01", "--course", &course],
        &[],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).expect("status is JSON")
}

#[test]
fn a_bad_setting_stops_with_its_name() {
    let s = setup();
    let course = s.course.path().to_string_lossy().to_string();
    let out = forge(
        s.config.path(),
        s.desk.path(),
        &["package-status", "P01", "--course", &course],
        &[("FORGE_JOB_MINUTES", "soon")],
    );
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("FORGE_JOB_MINUTES"),
        "the error must name the setting: {stderr}"
    );
}

#[test]
fn an_unknown_name_in_the_settings_file_is_named() {
    let s = setup();
    fs::create_dir_all(s.config.path().join("curriculum_forge")).expect("config folder");
    fs::write(
        s.config.path().join("curriculum_forge/settings.toml"),
        "FORGE_MODEL = \"gpt-6-luna\"\n",
    )
    .expect("settings");
    let course = s.course.path().to_string_lossy().to_string();
    let out = forge(
        s.config.path(),
        s.desk.path(),
        &["package-status", "P01", "--course", &course],
        &[],
    );
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("FORGE_MODEL") && stderr.contains("is not a forge setting"),
        "{stderr}"
    );
}

#[test]
fn a_fresh_package_reads_as_not_started() {
    let s = setup();
    let value = status(&s);
    assert_eq!(value["phase"], "preparing");
    assert_eq!(value["requested"], false);
}

#[test]
fn an_unknown_package_is_named() {
    let s = setup();
    let course = s.course.path().to_string_lossy().to_string();
    let out = forge(
        s.config.path(),
        s.desk.path(),
        &["package-status", "P99", "--course", &course],
        &[],
    );
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown_package"));
}

#[test]
fn start_package_requests_and_starts_the_background_job() {
    let s = setup();
    let course = s.course.path().to_string_lossy().to_string();
    let started = Instant::now();
    let out = forge(
        s.config.path(),
        s.desk.path(),
        &["start-package", "P01", "--course", &course],
        &[],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "start-package returns at once"
    );
    let value: Value = serde_json::from_slice(&out.stdout).expect("status is JSON");
    assert_eq!(value["requested"], true);
    let lock = s.course.path().join(".forge.lock");
    let mut pid = String::new();
    while pid.trim().is_empty() {
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "the background job never took the course lock"
        );
        thread::sleep(Duration::from_millis(50));
        pid = fs::read_to_string(&lock).unwrap_or_default();
    }
    while !s.course.path().join("packages/P01/sessions").exists() {
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "the job never posted its first agent job"
        );
        thread::sleep(Duration::from_millis(50));
    }
    let killed = Command::new("kill")
        .arg(pid.trim())
        .status()
        .expect("kill runs");
    assert!(killed.success());
    assert!(
        status(&s)["step"].as_u64().expect("a step") >= 1,
        "the plan step was committed"
    );
}

#[test]
fn start_package_never_touches_a_package_while_a_job_holds_the_lock() {
    let s = setup();
    let course = Course::open(s.course.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    let mut package = Package::open(&course, &id).expect("open P01");
    let next = package.state().clone();
    let writes = BTreeMap::from([("drafts/theory.md".to_string(), b"mid-commit".to_vec())]);
    package
        .commit_until(&writes, next, CommitStage::JournalWritten)
        .expect("a commit the running job hasn't finished");
    drop(package);
    let journal = s.course.path().join("packages/P01/commit-1.json");
    let lock = CourseLock::take(s.course.path()).expect("the running job's lock");
    let path = s.course.path().to_string_lossy().to_string();
    let out = forge(
        s.config.path(),
        s.desk.path(),
        &["start-package", "P01", "--course", &path],
        &[],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        journal.exists(),
        "start-package replayed the running job's journal"
    );
    assert_eq!(status(&s)["requested"], true, "the waiting request shows");
    drop(lock);
    let package = Package::open(&course, &id).expect("the job opens P01");
    assert!(
        package.status().requested,
        "the job takes the waiting request"
    );
    assert!(!Package::asked(&course, &id));
    assert!(!journal.exists(), "the job finishes its own commit");
}

#[test]
fn the_example_settings_file_loads() {
    let s = setup();
    fs::create_dir_all(s.config.path().join("curriculum_forge")).expect("config folder");
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../settings.example.toml");
    fs::copy(
        example,
        s.config.path().join("curriculum_forge/settings.toml"),
    )
    .expect("copy the example");
    assert_eq!(status(&s)["phase"], "preparing");
}

#[test]
fn status_says_waiting_for_your_ai_tool_while_a_job_is_untaken() {
    use agents::{FileDesk, JobDesk, JobTicket};
    let s = setup();
    let course = Course::open(s.course.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    Package::open(&course, &id)
        .expect("open P01")
        .request()
        .expect("the learner asks");
    let staging = s.desk.path().join("P01-v1-0002-write-code-a1");
    fs::create_dir_all(&staging).expect("a staging folder");
    for name in ["brief.md", "manifest.json"] {
        fs::write(staging.join(name), "{}").expect("a staged file");
    }
    let ticket = JobTicket {
        job_id: "P01-v1-0002-write-code-a1".to_string(),
        package: "P01".to_string(),
        role: "write-code".to_string(),
        staging_folder: staging.clone(),
        brief_path: staging.join("brief.md"),
        reply_schema_path: None,
        continue_helper: None,
        posted_unix: 1_000,
    };
    let desk = FileDesk::new(s.course.path());
    desk.post(&ticket).expect("the job is posted");
    let message = status(&s)["message"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(
        message.contains("waiting for your AI tool"),
        "status said: {message}"
    );
    desk.take("window-1", "codex", 1_010)
        .expect("a window takes it");
    let message = status(&s)["message"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(!message.contains("waiting for your AI tool"));
}

#[test]
fn a_proof_course_without_its_private_folder_pauses_before_any_job() {
    let s = setup();
    let settings = s.course.path().join("course.json");
    let text = fs::read_to_string(&settings).expect("course.json");
    fs::write(
        &settings,
        text.replace("\"proof\": false", "\"proof\": true"),
    )
    .expect("make it a proof course");
    let course = Course::open(s.course.path()).expect("the proof course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    Package::open(&course, &id)
        .expect("open P01")
        .request()
        .expect("the learner asks");
    let dir = s.course.path().to_string_lossy().to_string();
    let out = forge(
        s.config.path(),
        s.desk.path(),
        &["job", "P01", "--course", &dir],
        &[],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(status(&s)["phase"], "paused");
    let record = Package::open(&course, &id)
        .expect("open P01")
        .pause_record()
        .expect("a pause in force");
    assert_eq!(record.kind, package::PauseKind::Automatic);
    assert!(
        record.reason.contains("FORGE_PRIVATE_DIR"),
        "{}",
        record.reason
    );
    let staged = fs::read_dir(s.desk.path())
        .map(Iterator::count)
        .unwrap_or_default();
    assert_eq!(staged, 0, "no job was posted");
}

#[test]
fn status_flags_a_week_past_its_usage_target() {
    let s = setup();
    let course = Course::open(s.course.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    let mut package = Package::open(&course, &id).expect("open P01");
    assert_eq!(status(&s)["over_usage_target"], false);
    package
        .record_usage(package::UsageEntry {
            session_id: "P01-v1-0002-write-code-a1".to_string(),
            whose: package::Whose::Helper,
            role: "write-code".to_string(),
            tool: "codex".to_string(),
            model: "gpt-6-luna".to_string(),
            input_tokens: package::USAGE_TARGET_TOKENS,
            cached_input_tokens: 0,
            output_tokens: 1,
            taken_unix: 1_000,
            handed_in_unix: Some(1_100),
            state: package::UsageState::Known,
        })
        .expect("usage");
    let value = status(&s);
    assert_eq!(value["over_usage_target"], true);
    assert!(
        value["message"]
            .as_str()
            .is_some_and(|m| m.contains("past its usage target"))
    );
}

/// Runs the Stop hook as a window with this session id would, and gives what it printed.
fn stop_check(s: &Setup, window: &str) -> String {
    use std::io::Write;
    let course = s.course.path().to_string_lossy().to_string();
    let mut child = Command::new(env!("CARGO_BIN_EXE_forge"))
        .args(["stop-check", "--course", &course])
        .env("XDG_CONFIG_HOME", s.config.path())
        .env("FORGE_DESK_DIR", s.desk.path())
        .env_remove("FORGE_COURSE_DIR")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("forge runs");
    let hook = serde_json::json!({"session_id": window, "hook_event_name": "Stop"});
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(hook.to_string().as_bytes())
        .expect("the hook input");
    let out = child.wait_with_output().expect("forge ends");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).to_string()
}

#[test]
fn the_stop_check_keeps_a_window_going_only_while_its_package_moves() {
    let s = setup();
    assert_eq!(stop_check(&s, "w1"), "", "nothing was started");
    let course = Course::open(s.course.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    Package::open(&course, &id)
        .expect("open P01")
        .request()
        .expect("the learner asks");
    let push: Value = serde_json::from_str(&stop_check(&s, "w1")).expect("a hook answer");
    assert_eq!(push["decision"], "block");
    assert!(
        push["reason"]
            .as_str()
            .unwrap_or_default()
            .contains("next_job"),
        "{push}"
    );
    assert_eq!(
        stop_check(&s, "w1"),
        "",
        "nothing moved since the last push"
    );
    fs::create_dir_all(
        s.course
            .path()
            .join("packages/P01/sessions/P01-v1-0003-write-code-a1"),
    )
    .expect("a new job");
    let again: Value = serde_json::from_str(&stop_check(&s, "w1")).expect("a hook answer");
    assert_eq!(again["decision"], "block", "the package moved");
    let other: Value = serde_json::from_str(&stop_check(&s, "w2")).expect("a hook answer");
    assert_eq!(
        other["decision"], "block",
        "another window keeps its own memory"
    );
    let missing = forge(
        s.config.path(),
        s.desk.path(),
        &["stop-check", "--course", "/nowhere/at/all"],
        &[],
    );
    assert!(missing.status.success() && missing.stdout.is_empty());
}

#[test]
fn the_stop_check_counts_a_waiting_start_and_never_writes_through_a_link() {
    let s = setup();
    let course = Course::open(s.course.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    Package::ask(&course, &id).expect("the learner asks");
    let push: Value = serde_json::from_str(&stop_check(&s, "w1")).expect("a hook answer");
    assert_eq!(
        push["decision"], "block",
        "a start the job hasn't taken is a move"
    );
    let memory = s.desk.path().join(".forge-stop-checks");
    let target = s.desk.path().join("precious.json");
    fs::write(&target, "keep me").expect("a file to protect");
    for entry in fs::read_dir(&memory).expect("the memory folder") {
        let path = entry.expect("an entry").path();
        fs::remove_file(&path).expect("drop the memory");
        std::os::unix::fs::symlink(&target, &path).expect("plant a link");
    }
    let again: Value = serde_json::from_str(&stop_check(&s, "w1")).expect("a hook answer");
    assert_eq!(again["decision"], "block", "a link is no memory");
    assert_eq!(fs::read_to_string(&target).expect("still there"), "keep me");
}

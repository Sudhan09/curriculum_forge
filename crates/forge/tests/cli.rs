//! The command line: settings are checked at start, and start-package hands off to a background job.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use std::thread;
use std::time::{Duration, Instant};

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

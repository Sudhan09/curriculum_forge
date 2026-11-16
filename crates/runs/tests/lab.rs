//! Lesson code runs in a locked-down lab container and comes back as a recorded run.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use course::Course;
use recording::{Event, RecordedRun};
use runs::{ContainerLab, Lab, Runs};

fn code() -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([(
        "code/double.py".to_string(),
        b"def double(x):\n    return x * 2\n\nprint(double(3))\n".to_vec(),
    )])
}

/// The container tool CI asks for, or auto when none is named.
fn tool() -> String {
    std::env::var("FORGE_CONTAINER_TOOL").unwrap_or_else(|_| "auto".to_string())
}

fn course() -> (testkit::TempDir, Course) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    (dir, course)
}

fn only_run(recordings: &package::Recordings) -> RecordedRun {
    assert_eq!(recordings.runs.len(), 1);
    let bytes = recordings.runs.values().next().expect("one run");
    RecordedRun::parse(bytes).expect("a valid recorded run")
}

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn a_python_script_is_recorded_in_the_lab() {
    let (_dir, course) = course();
    let lab = ContainerLab::detect(&tool()).expect("Podman or Docker answers");
    let recordings = Runs::new(lab)
        .record_package(&course, &code())
        .expect("the script is recorded");
    let run = only_run(&recordings);
    assert_eq!(run.exit_code, 0);
    assert_eq!(run.output, "6\n");
    assert!(
        run.steps
            .iter()
            .any(|s| s.event == Event::Call && s.function == "double")
    );
    assert!(
        run.steps
            .iter()
            .any(|s| s.event == Event::Return && s.function == "double")
    );
    assert!(run.image_digest.starts_with("sha256:"));
}

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn a_lesson_run_cannot_reach_the_internet() {
    let (_dir, course) = course();
    let lab = ContainerLab::detect(&tool()).expect("Podman or Docker answers");
    let probe = "import socket\ntry:\n    socket.create_connection(('1.1.1.1', 53), timeout=3)\n    print('online')\nexcept OSError:\n    print('offline')\n";
    let code = BTreeMap::from([("code/probe.py".to_string(), probe.as_bytes().to_vec())]);
    let run = only_run(
        &Runs::new(lab)
            .record_package(&course, &code)
            .expect("the probe runs"),
    );
    assert_eq!(run.output, "offline\n");
}

#[test]
fn the_same_inputs_give_the_same_recording_id() {
    let (_dir, course) = course();
    let first = Runs::new(testkit::FakeLab::default())
        .record_package(&course, &code())
        .expect("recorded");
    let second = Runs::new(testkit::FakeLab::default())
        .record_package(&course, &code())
        .expect("recorded");
    assert_eq!(
        first.runs.keys().collect::<Vec<_>>(),
        second.runs.keys().collect::<Vec<_>>()
    );
}

#[test]
fn every_run_has_no_network_and_a_read_only_code_mount() {
    let (_dir, course) = course();
    let lab = testkit::FakeLab::default();
    let runs = Runs::new(lab);
    runs.record_package(&course, &code()).expect("recorded");
    let spec = runs
        .lab()
        .specs
        .lock()
        .expect("specs")
        .first()
        .cloned()
        .expect("one spec");
    let args = ContainerLab::detect("auto")
        .map(|l| l.arguments(&spec, "n"))
        .unwrap_or_default();
    if !args.is_empty() {
        assert!(
            args.windows(2)
                .any(|w| w[0] == "--network" && w[1] == "none")
        );
        assert!(args.iter().any(|a| a.ends_with(":/code:ro")));
        assert!(args.iter().any(|a| a == "--read-only"));
    }
    assert!(
        spec.mounts
            .iter()
            .any(|m| m.container == "/code" && m.read_only)
    );
}

#[test]
fn fake_lab_answers_without_a_container() {
    let spec = runs::RunSpec {
        image: "x@sha256:0".to_string(),
        command: vec![],
        mounts: vec![],
        workdir: "/".to_string(),
        memory_mb: 1,
        seconds: 1,
    };
    assert_eq!(
        testkit::FakeLab::default()
            .run(&spec)
            .expect("runs")
            .exit_code,
        0
    );
}

#[test]
fn docker_runs_as_the_owner_of_the_writable_folder() {
    let out = testkit::TempDir::new("out").expect("an out folder");
    let spec = runs::RunSpec {
        image: "x@sha256:0".to_string(),
        command: vec![],
        mounts: vec![runs::Mount {
            host: out.path().to_path_buf(),
            container: "/out".to_string(),
            read_only: false,
        }],
        workdir: "/".to_string(),
        memory_mb: 1,
        seconds: 1,
    };
    let args = ContainerLab::for_tool("docker").arguments(&spec, "n");
    assert!(
        args.windows(2)
            .any(|w| w[0] == "--user" && w[1].contains(':')),
        "{args:?}"
    );
    let podman = ContainerLab::for_tool("podman").arguments(&spec, "n");
    assert!(
        !podman.iter().any(|a| a == "--user"),
        "rootless Podman's root is already the host user"
    );
}

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn the_pinned_image_is_present_and_a_made_up_one_is_not() {
    let (_dir, course) = course();
    let lab = ContainerLab::detect(&tool()).expect("Podman or Docker answers");
    let pinned = course.lab().images.get("python").expect("a python image");
    assert!(lab.has_image(pinned).expect("the tool answers"));
    assert!(
        !lab.has_image("localhost/forge-no-such-image:never")
            .expect("the tool answers")
    );
}

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn a_recorded_run_replays_on_this_computer() {
    let (_dir, course) = course();
    let runs = Runs::new(ContainerLab::detect(&tool()).expect("Podman or Docker answers"));
    let recorded = runs
        .record_package(&course, &code())
        .expect("the script is recorded");
    assert!(
        runs.replays(&course, &code(), &recorded.runs)
            .expect("the replay runs")
    );
    let other = BTreeMap::from([("code/double.py".to_string(), b"print(7)\n".to_vec())]);
    assert!(
        !runs
            .replays(&course, &other, &recorded.runs)
            .expect("the replay runs")
    );
}

/// The script the lab was asked to run for a package's code.
fn entry_for(code: &[(&str, &str)]) -> String {
    let (_dir, course) = course();
    let runs = Runs::new(testkit::FakeLab::default());
    let code: BTreeMap<String, Vec<u8>> = code
        .iter()
        .map(|(path, text)| ((*path).to_string(), text.as_bytes().to_vec()))
        .collect();
    runs.record_package(&course, &code).expect("recorded");
    let spec = runs
        .lab()
        .specs
        .lock()
        .expect("specs")
        .first()
        .cloned()
        .expect("one spec");
    spec.command.last().cloned().unwrap_or_default()
}

#[test]
fn the_lab_runs_the_codes_main_py() {
    let package = [
        ("code/src/tool/__init__.py", "from .core import double\n"),
        (
            "code/src/tool/core.py",
            "def double(x):\n    return x * 2\n",
        ),
        ("code/tests/test_core.py", "def test_double():\n    pass\n"),
    ];
    let mut with_main = package.to_vec();
    with_main.push((
        "code/main.py",
        "from tool import double\nprint(double(3))\n",
    ));
    assert_eq!(entry_for(&with_main), "/code/main.py");
    assert_eq!(
        entry_for(&package),
        "/code/src/tool/core.py",
        "never an __init__.py or a test"
    );
}

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn a_main_py_imports_its_package_from_src() {
    let (_dir, course) = course();
    let lab = ContainerLab::detect(&tool()).expect("Podman or Docker answers");
    let code = BTreeMap::from([
        (
            "code/src/tool/__init__.py".to_string(),
            b"from .core import double\n".to_vec(),
        ),
        (
            "code/src/tool/core.py".to_string(),
            b"def double(x):\n    return x * 2\n".to_vec(),
        ),
        (
            "code/main.py".to_string(),
            b"from tool import double\nprint(double(3))\n".to_vec(),
        ),
    ]);
    let run = only_run(
        &Runs::new(lab)
            .record_package(&course, &code)
            .expect("recorded"),
    );
    assert_eq!((run.exit_code, run.output.as_str()), (0, "6\n"));
}

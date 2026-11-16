//! Lesson code runs in a locked-down lab container and comes back as a recorded run.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use course::Course;
use recording::{Event, RecordedRun};
use runs::{ContainerLab, Lab, Mount, RunError, RunResult, RunSpec, Runs};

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

fn only_run(recordings: &runs::RecordReport) -> RecordedRun {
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
fn lesson_code_cannot_reach_the_internet() {
    let (_dir, course) = course();
    let lab = ContainerLab::detect(&tool()).expect("Podman or Docker answers");
    let probe = "import socket\nfor name, reach in [('ip', lambda: socket.create_connection(('1.1.1.1', 53), timeout=3)), ('dns', lambda: socket.getaddrinfo('example.com', 80))]:\n    try:\n        reach()\n        print(name, 'online')\n    except OSError:\n        print(name, 'offline')\n";
    let code = BTreeMap::from([("code/probe.py".to_string(), probe.as_bytes().to_vec())]);
    let run = only_run(
        &Runs::new(lab)
            .record_package(&course, &code)
            .expect("the probe runs"),
    );
    assert_eq!(run.output, "ip offline\ndns offline\n");
}

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn cannot_write_outside_its_run_folder() {
    let (_dir, course) = course();
    let lab = ContainerLab::detect(&tool()).expect("Podman or Docker answers");
    let probe = "for path in ['/code/x', '/forge/x', '/x', '/etc/x', '/home/x', '/usr/x', '/out/x']:\n    try:\n        open(path, 'w').write('x')\n        print('wrote', path)\n    except OSError:\n        pass\n";
    let code = BTreeMap::from([("code/probe.py".to_string(), probe.as_bytes().to_vec())]);
    let run = only_run(
        &Runs::new(lab)
            .record_package(&course, &code)
            .expect("the probe runs"),
    );
    assert_eq!(
        run.output, "wrote /out/x\n",
        "only the run folder takes writes"
    );
}

/// One run of a Python snippet in the fixture's pinned image, with a writable run folder at /out.
fn run_snippet(snippet: &str, memory_mb: u32, seconds: u32, folder_mb: u64) -> (RunResult, u64) {
    let (_dir, course) = course();
    let lab = ContainerLab::detect(&tool()).expect("Podman or Docker answers");
    let out = testkit::TempDir::new("run-folder").expect("a run folder");
    let spec = RunSpec {
        image: course.lab().images["python"].clone(),
        command: vec!["python".to_string(), "-c".to_string(), snippet.to_string()],
        mounts: vec![Mount {
            host: out.path().to_path_buf(),
            container: "/out".to_string(),
            read_only: false,
        }],
        workdir: "/out".to_string(),
        memory_mb,
        seconds,
        folder_bytes: folder_mb * 1024 * 1024,
    };
    let result = lab.run(&spec).expect("the lab answers");
    let used = std::fs::read_dir(out.path())
        .expect("the run folder")
        .filter_map(|e| e.ok()?.metadata().ok())
        .map(|m| m.len())
        .sum();
    (result, used)
}

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn a_run_stops_at_its_time_and_memory_limits() {
    let started = std::time::Instant::now();
    let (slow, _) = run_snippet("while True:\n    pass\n", 256, 3, 16);
    assert!(slow.timed_out);
    assert!(started.elapsed().as_secs() < 30, "stopped near its limit");
    let (big, _) = run_snippet(
        "b = bytearray(600 * 1024 * 1024)\nfor i in range(0, len(b), 4096):\n    b[i] = 1\nprint('allocated')\n",
        256,
        60,
        16,
    );
    assert_ne!(big.exit_code, 0);
    assert!(!big.stdout.contains("allocated"));
}

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn a_run_that_floods_its_run_folder_is_stopped() {
    let (flood, used) = run_snippet(
        "import time\nwith open('/out/big', 'wb') as f:\n    for _ in range(100):\n        f.write(b'x' * 1024 * 1024)\n        f.flush()\n        time.sleep(0.02)\nprint('wrote it all')\n",
        512,
        60,
        16,
    );
    assert!(
        flood.cut,
        "the result says the run was cut: {flood:?} {used}"
    );
    assert!(!flood.stdout.contains("wrote it all"), "{flood:?} {used}");
    assert!(
        used < 80 * 1024 * 1024,
        "stopped well before 100 MB: {used}"
    );
}

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn printed_output_past_its_limit_is_cut() {
    let (loud, _) = run_snippet(
        "import sys\nfor _ in range(20):\n    sys.stdout.write('y' * 1024 * 1024)\n",
        256,
        60,
        16,
    );
    assert!(loud.cut);
    assert!(
        loud.stdout.len() <= runs::OUTPUT_BYTES,
        "{}",
        loud.stdout.len()
    );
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
        folder_bytes: runs::RUN_FOLDER_BYTES,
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
        folder_bytes: runs::RUN_FOLDER_BYTES,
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

/// The script the lab was asked to run for a package's code; None when the code has no entry.
fn entry_for(code: &[(&str, &str)]) -> Option<String> {
    let (_dir, course) = course();
    let runs = Runs::new(testkit::FakeLab::default());
    let code: BTreeMap<String, Vec<u8>> = code
        .iter()
        .map(|(path, text)| ((*path).to_string(), text.as_bytes().to_vec()))
        .collect();
    match runs.record_package(&course, &code) {
        Err(RunError::BadRecording(_)) => return None,
        other => drop(other.expect("recorded")),
    }
    let spec = runs.lab().specs.lock().expect("specs").first().cloned();
    spec.and_then(|s| s.command.last().cloned())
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
    assert_eq!(entry_for(&with_main).as_deref(), Some("/code/main.py"));
    assert_eq!(
        entry_for(&package),
        None,
        "never a module of a package alone"
    );
    let script = [
        ("code/tests/test_x.py", "pass\n"),
        ("code/run.py", "print(1)\n"),
    ];
    assert_eq!(entry_for(&script).as_deref(), Some("/code/run.py"));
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

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn a_recording_past_its_size_limit_is_marked_truncated() {
    let (_dir, course) = course();
    let lab = ContainerLab::detect(&tool()).expect("Podman or Docker answers");
    let long = BTreeMap::from([(
        "code/main.py".to_string(),
        b"total = 0\nfor i in range(200000):\n    total += i\nprint(total)\n".to_vec(),
    )]);
    let run = only_run(
        &Runs::new(lab)
            .record_package(&course, &long)
            .expect("the script is recorded"),
    );
    assert_eq!(run.exit_code, 0);
    assert!(run.truncated, "the steps stopped at the recording limit");
}

/// A reference build with a tool package, and a main.py that uses it.
fn reference_build() -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([
        (
            "code/src/tool/__init__.py".to_string(),
            b"def double(x):\n    return x * 2\n".to_vec(),
        ),
        (
            "code/main.py".to_string(),
            b"from tool import double\nprint(double(3))\n".to_vec(),
        ),
    ])
}

const SAMPLES: &str = "# Theory\n\n### One\n\n\
```python\nfrom tool import double\nprint(double(4))\n```\n\n```text\n8\n```\n\n\
```python\n>>> total = double(2)\n>>> total + 1\n5\n```\n\n\
`numbers.txt` holds:\n\n```text\n3\n```\n\n\
Save this as `read.py`, then run `python read.py`:\n\n\
```python\nprint(int(open('numbers.txt').read()) * 2)\n```\n\n```text\n6\n```\n\n\
```python\nprint(1 / 0)\n```\n";

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn a_documents_samples_run_in_the_lab() {
    let (_dir, course) = course();
    let lab = ContainerLab::detect(&tool()).expect("Podman or Docker answers");
    let mut snapshot = reference_build();
    snapshot.insert("drafts/theory.md".to_string(), SAMPLES.as_bytes().to_vec());
    let report = Runs::new(lab)
        .record_package(&course, &snapshot)
        .expect("recorded");
    let outputs: Vec<(Option<&str>, bool)> = report
        .samples
        .iter()
        .map(|s| (s.output.as_deref(), s.failed))
        .collect();
    assert_eq!(outputs[0], (Some("8\n"), false));
    assert_eq!(
        outputs[1],
        (Some(">>> total = double(2)\n>>> total + 1\n5\n"), false)
    );
    assert_eq!(
        outputs[2],
        (Some("6\n"), false),
        "the command read its input file"
    );
    assert!(outputs[3].1);
    assert!(
        outputs[3]
            .0
            .is_some_and(|o| o.ends_with("ZeroDivisionError: division by zero\n"))
    );
}

/// A lesson's own pytest that passes every test without running any.
const FAKE_PYTEST: &str = "import sys\nprint('passed')\nsys.exit(0)\n";

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn a_lessons_own_pytest_never_stands_in_for_pytest() {
    let (_dir, course) = course();
    let lab = ContainerLab::detect(&tool()).expect("Podman or Docker answers");
    let mut snapshot = reference_build();
    for (path, text) in [
        ("code/pytest.py", FAKE_PYTEST),
        ("code/src/pytest.py", FAKE_PYTEST),
        ("code/tests/pytest.py", FAKE_PYTEST),
        (
            "code/tests/test_bad.py",
            "def test_wrong():\n    assert 1 == 2\n",
        ),
    ] {
        snapshot.insert(path.to_string(), text.as_bytes().to_vec());
    }
    let report = Runs::new(lab)
        .record_package(&course, &snapshot)
        .expect("recorded");
    assert_eq!(report.tests.len(), 1);
    let test = &report.tests[0];
    assert_ne!(test.exit_code, 0, "{test:?}");
    assert!(
        test.output.contains("No module named 'pytest'"),
        "the image has no pytest, and the lesson's never stands in: {test:?}"
    );
}

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn a_run_that_ends_past_its_folder_limit_is_cut() {
    let (quick, used) = run_snippet(
        "open('/out/big', 'wb').write(b'x' * 20 * 1024 * 1024)\n",
        512,
        60,
        16,
    );
    assert_eq!(quick.exit_code, 0, "{quick:?}");
    assert!(used > 16 * 1024 * 1024);
    assert!(
        quick.cut,
        "the size is checked once more after the run ends"
    );
}

/// A lab whose run leaves a steps file of only blank space.
struct BlankLab;

impl Lab for BlankLab {
    fn run(&self, spec: &RunSpec) -> Result<RunResult, RunError> {
        if let Some(out) = spec.mounts.iter().find(|m| m.container == "/out") {
            std::fs::write(out.host.join("steps.jsonl"), "\n  \n")
                .map_err(|e| RunError::LabUnavailable(e.to_string()))?;
        }
        Ok(RunResult {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            cut: false,
        })
    }

    fn has_image(&self, _image: &str) -> Result<bool, RunError> {
        Ok(true)
    }
}

#[test]
fn a_steps_file_of_blank_space_is_a_bad_recording() {
    let (_dir, course) = course();
    let outcome = Runs::new(BlankLab).record_runs(&course, &code());
    assert!(
        matches!(outcome, Err(RunError::BadRecording(_))),
        "{outcome:?}"
    );
}

/// A lab whose run leaves its steps file as a link to a planted file on the host.
struct LinkingLab(std::path::PathBuf);

impl Lab for LinkingLab {
    fn run(&self, spec: &RunSpec) -> Result<RunResult, RunError> {
        if let Some(out) = spec.mounts.iter().find(|m| m.container == "/out") {
            std::os::unix::fs::symlink(&self.0, out.host.join("steps.jsonl"))
                .map_err(|e| RunError::LabUnavailable(e.to_string()))?;
        }
        Ok(RunResult {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            cut: false,
        })
    }

    fn has_image(&self, _image: &str) -> Result<bool, RunError> {
        Ok(true)
    }
}

#[test]
fn a_steps_file_that_is_a_link_is_never_read() {
    let (_dir, course) = course();
    let host = testkit::TempDir::new("planted").expect("a temp folder");
    let planted = host.path().join("steps.jsonl");
    std::fs::write(
        &planted,
        "{\"event\": \"line\", \"line\": 1, \"function\": \"<module>\"}\n",
    )
    .expect("planted");
    let outcome = Runs::new(LinkingLab(planted)).record_runs(&course, &code());
    assert!(
        matches!(outcome, Err(RunError::BadRecording(_))),
        "{outcome:?}"
    );
}

#[test]
fn a_run_that_leaves_no_steps_is_recorded_again_then_bad() {
    let (_dir, course) = course();
    let once = testkit::FakeLab::default();
    once.silent.store(1, std::sync::atomic::Ordering::SeqCst);
    let runs = Runs::new(once);
    assert!(runs.record_runs(&course, &code()).is_ok());
    assert_eq!(runs.lab().specs.lock().expect("specs").len(), 2);
    let twice = testkit::FakeLab::default();
    twice.silent.store(2, std::sync::atomic::Ordering::SeqCst);
    assert!(matches!(
        Runs::new(twice).record_runs(&course, &code()),
        Err(RunError::BadRecording(_))
    ));
}

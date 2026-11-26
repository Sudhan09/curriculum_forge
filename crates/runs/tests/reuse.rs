//! A recording is reused while its inputs are unchanged, and made again once when it comes back bad.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::fs;
use std::sync::atomic::{AtomicU32, Ordering};

use course::Course;
use runs::{Lab, RunError, RunResult, RunSpec, Runs};

const GOOD: &str = "{\"event\": \"call\", \"line\": 1, \"function\": \"double\"}\n";

/// A lab that counts its runs and writes the given steps where the recorder would.
struct CountingLab {
    runs: AtomicU32,
    steps: &'static str,
}

impl Lab for CountingLab {
    fn run(&self, spec: &RunSpec) -> Result<RunResult, RunError> {
        self.runs.fetch_add(1, Ordering::SeqCst);
        if let Some(out) = spec.mounts.iter().find(|m| m.container == "/out") {
            fs::write(out.host.join("steps.jsonl"), self.steps).expect("write the steps");
        }
        Ok(RunResult {
            exit_code: 0,
            stdout: "6\n".to_string(),
            stderr: String::new(),
            timed_out: false,
            cut: false,
        })
    }

    fn has_image(&self, _image: &str) -> Result<bool, RunError> {
        Ok(true)
    }
}

fn runs(steps: &'static str) -> Runs<CountingLab> {
    Runs::new(CountingLab {
        runs: AtomicU32::new(0),
        steps,
    })
}

fn course() -> (testkit::TempDir, Course) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    (dir, course)
}

fn code() -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([("code/main.py".to_string(), b"print(2 * 3)\n".to_vec())])
}

#[test]
fn an_unchanged_package_reuses_its_recording() {
    let (_dir, course) = course();
    let runs = runs(GOOD);
    let first = runs.record_package(&course, &code()).expect("recorded");
    let mut snapshot = code();
    for (id, bytes) in &first.runs {
        snapshot.insert(format!("runs/{id}.json"), bytes.clone());
    }
    assert_eq!(
        runs.record_package(&course, &snapshot).expect("reused"),
        first
    );
    assert_eq!(runs.lab().runs.load(Ordering::SeqCst), 1, "no second run");
    for bytes in snapshot.values_mut().filter(|b| b.starts_with(b"{")) {
        *bytes = b"{\"broken\"".to_vec();
    }
    assert_eq!(
        runs.record_package(&course, &snapshot)
            .expect("recorded again"),
        first
    );
    assert_eq!(
        runs.lab().runs.load(Ordering::SeqCst),
        2,
        "a corrupt one is made again"
    );
}

#[test]
fn a_recording_that_comes_back_bad_twice_is_a_bad_recording() {
    let (_dir, course) = course();
    let runs = runs("not a step\n");
    match runs.record_package(&course, &code()) {
        Err(RunError::BadRecording(_)) => {}
        other => panic!("expected BadRecording, got {other:?}"),
    }
    assert_eq!(runs.lab().runs.load(Ordering::SeqCst), 2, "made again once");
}

fn tested_code() -> BTreeMap<String, Vec<u8>> {
    let mut code = code();
    let test = b"def test_six():\n    assert 2 * 3 == 6\n".to_vec();
    code.insert("code/tests/test_main.py".to_string(), test);
    code
}

#[test]
fn code_that_replays_and_passes_its_tests_is_recorded() {
    let (_dir, course) = course();
    let runs = Runs::new(testkit::FakeLab::default());
    let recorded = runs.record_code(&course, &tested_code()).expect("recorded");
    assert_eq!(recorded.len(), 1);
    let lab_runs = runs.lab().specs.lock().expect("specs").len();
    assert_eq!(lab_runs, 3, "the recording, its replay and the given test");
}

#[test]
fn code_whose_run_changes_is_a_bad_recording() {
    let (_dir, course) = course();
    let lab = testkit::FakeLab::default();
    lab.outputs
        .lock()
        .expect("outputs")
        .extend(["6\n".to_string(), "7\n".to_string()]);
    let outcome = Runs::new(lab).record_code(&course, &tested_code());
    assert!(
        matches!(&outcome, Err(RunError::BadRecording(why)) if why.contains("a second time")),
        "{outcome:?}"
    );
}

#[test]
fn code_whose_given_test_fails_is_a_bad_recording() {
    let (_dir, course) = course();
    let lab = testkit::FakeLab::default();
    lab.exit_codes.lock().expect("exit codes").extend([0, 0, 1]);
    let outcome = Runs::new(lab).record_code(&course, &tested_code());
    assert!(
        matches!(&outcome, Err(RunError::BadRecording(why)) if why.contains("code/tests/test_main.py")),
        "{outcome:?}"
    );
}

#[test]
fn a_failing_given_test_is_a_run_failure() {
    let test = |file: &str, exit_code: i32, timed_out: bool| runs::TestRun {
        file: file.to_string(),
        exit_code,
        output: String::new(),
        timed_out,
    };
    let report = runs::RecordReport {
        tests: vec![
            test("code/tests/test_a.py", 0, false),
            test("code/tests/test_b.py", 1, false),
            test("code/tests/test_c.py", 0, true),
        ],
        ..runs::RecordReport::default()
    };
    let failed: Vec<String> = report
        .failed_tests()
        .into_iter()
        .map(|(file, _)| file)
        .collect();
    assert_eq!(failed, ["code/tests/test_b.py", "code/tests/test_c.py"]);
}

#[test]
fn each_drill_is_recorded_as_its_own_run() {
    let (_dir, course) = course();
    let mut code = code();
    for drill in ["code/drills/bug1.py", "code/drills/g1.py"] {
        code.insert(drill.to_string(), b"print('symptom')\n".to_vec());
    }
    let runs = runs(GOOD);
    let recorded = runs.record_runs(&course, &code).expect("recorded");
    let entries: Vec<String> = recorded
        .values()
        .map(|b| recording::RecordedRun::parse(b).expect("a run").entry)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    assert_eq!(
        entries,
        ["code/drills/bug1.py", "code/drills/g1.py", "code/main.py"]
    );
    assert_eq!(
        runs.lab().runs.load(Ordering::SeqCst),
        3,
        "one lab run each"
    );
}

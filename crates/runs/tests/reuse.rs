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

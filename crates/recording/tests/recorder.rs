//! The Python recorder's output reads as the steps of a recorded run.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;
use std::path::Path;
use std::process::Command;

use recording::{Event, RecordedRun, Step};

fn record(script: &str) -> Vec<Step> {
    let folder = std::env::temp_dir().join(format!("recording-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("make a scratch folder");
    let code = folder.join("lesson.py");
    fs::write(&code, script).expect("write the lesson");
    let out = folder.join("steps.jsonl");
    let recorder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../runners/python/recorder.py");
    let status = Command::new("python3")
        .arg(&recorder)
        .arg("--out")
        .arg(&out)
        .arg(&code)
        .status()
        .expect("python3 runs the recorder");
    assert!(status.success(), "the recorder failed on a working script");
    let steps = Step::parse_lines(&fs::read(&out).expect("the recorder wrote its steps"))
        .expect("the steps parse");
    let _cleaned = fs::remove_dir_all(&folder);
    steps
}

#[test]
fn python_recorder_output_parses_as_a_recorded_run() {
    let steps = record("def double(x):\n    return x * 2\n\nprint(double(3))\n");
    assert!(
        steps
            .iter()
            .any(|s| s.event == Event::Call && s.function == "double")
    );
    assert!(
        steps
            .iter()
            .any(|s| s.event == Event::Return && s.function == "double")
    );
    let run = RecordedRun {
        schema: recording::SCHEMA,
        recording_id: "a".repeat(64),
        code_file: "lesson.py".to_string(),
        code_hash: "b".repeat(64),
        entry: "lesson.py".to_string(),
        image_digest: "sha256:".to_string() + &"c".repeat(64),
        steps,
        output: "6\n".to_string(),
        exit_code: 0,
        truncated: false,
    };
    assert_eq!(
        RecordedRun::parse(run.to_json().as_bytes()).expect("the run reads back"),
        run
    );
}

#[test]
fn a_recording_with_an_unknown_schema_is_bad() {
    let text = r#"{"schema": 2, "recording_id": "", "code_file": "", "code_hash": "", "entry": "", "image_digest": "", "steps": [], "output": "", "exit_code": 0, "truncated": false}"#;
    assert!(RecordedRun::parse(text.as_bytes()).is_err());
}

#[test]
fn a_value_absent_at_a_step_is_none() {
    let steps = Step::parse_lines(
        b"{\"event\": \"line\", \"line\": 1, \"function\": \"f\", \"values\": {\"x\": 3}}\n",
    )
    .expect("one step parses");
    let run = RecordedRun {
        schema: 1,
        recording_id: "a".repeat(64),
        code_file: String::new(),
        code_hash: "b".repeat(64),
        entry: String::new(),
        image_digest: String::new(),
        steps,
        output: String::new(),
        exit_code: 0,
        truncated: false,
    };
    assert_eq!(run.value_at(0, "x"), Some(&serde_json::json!(3)));
    assert_eq!(run.value_at(0, "y"), None);
    assert_eq!(run.value_at(5, "x"), None);
}

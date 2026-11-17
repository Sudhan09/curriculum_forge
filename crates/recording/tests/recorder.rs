//! The Python recorder's output reads as the steps of a recorded run.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use recording::{Event, RecordedRun, Step};

static CALLS: AtomicU32 = AtomicU32::new(0);

fn record(script: &str) -> Vec<Step> {
    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    let folder = std::env::temp_dir().join(format!("recording-{}-{call}", std::process::id()));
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

#[test]
fn an_async_recording_reads_back_with_its_task_steps() {
    let steps = record(concat!(
        "import asyncio\n\n",
        "async def nap():\n",
        "    await asyncio.sleep(0.01)\n\n",
        "async def main():\n",
        "    await asyncio.create_task(nap(), name=\"a\")\n\n",
        "asyncio.run(main())\n",
    ));
    let waits: Vec<&Step> = steps
        .iter()
        .filter(|s| s.event == Event::TaskWait && s.task.as_deref() == Some("a"))
        .collect();
    assert!(!waits.is_empty(), "task a waits on its sleep");
    assert!(waits.iter().all(|s| s.time.is_some()));
    assert!(steps.iter().all(|s| s.file.as_deref() == Some("lesson.py")));
}

/// A one-step run whose task step has the given time and value.
fn timed_run(time: f64, value: i64) -> RecordedRun {
    let line = format!(
        "{{\"event\": \"task_resume\", \"line\": 4, \"function\": \"nap\", \"task\": \"a\", \"time\": {time}, \"values\": {{\"n\": {value}}}}}\n"
    );
    RecordedRun {
        schema: recording::SCHEMA,
        recording_id: "a".repeat(64),
        code_file: String::new(),
        code_hash: "b".repeat(64),
        entry: String::new(),
        image_digest: String::new(),
        steps: Step::parse_lines(line.as_bytes()).expect("the task step parses"),
        output: String::new(),
        exit_code: 0,
        truncated: false,
    }
}

#[test]
fn runs_that_differ_only_in_step_times_replay_as_each_other() {
    assert!(timed_run(0.5, 1).replays_as(&timed_run(0.9, 1)));
    assert!(!timed_run(0.5, 1).replays_as(&timed_run(0.5, 2)));
}

#[test]
fn two_runs_that_differ_name_the_value_that_changed() {
    assert_eq!(timed_run(0.5, 1).difference(&timed_run(0.9, 1)), None);
    let change = timed_run(0.5, 1)
        .difference(&timed_run(0.5, 2))
        .expect("the value changed");
    assert!(change.contains("`n`"), "{change}");
    assert!(change.contains("line 4 in nap"), "{change}");
    assert!(change.contains("was 1 in one run and 2"), "{change}");
}

#[test]
fn a_whole_number_a_picture_cant_read_exactly_is_text_from_recorder_to_run() {
    let steps =
        record("def look():\n    big = 2**64\n    edge = 2**53 - 1\n    return big\n\nlook()\n");
    let back = steps
        .iter()
        .rfind(|s| s.event == Event::Return && s.function == "look")
        .expect("look returns");
    assert_eq!(
        back.values["big"],
        serde_json::json!("18446744073709551616")
    );
    assert_eq!(
        back.values["edge"],
        serde_json::json!(9_007_199_254_740_991_u64)
    );

    for raw in [
        "18446744073709551616",
        "9007199254740992",
        "-9007199254740992",
    ] {
        let line = format!(
            "{{\"event\": \"line\", \"line\": 1, \"function\": \"f\", \"values\": {{\"x\": {raw}, \"note\": \"{raw}\"}}}}\n"
        );
        let error = Step::parse_lines(line.as_bytes())
            .expect_err("a raw number past 2^53 - 1 is refused, not rounded")
            .to_string();
        assert!(error.contains(raw), "{error}");
    }
}

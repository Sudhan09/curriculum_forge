//! The Output replay check: each sample's shown output against its run, the given tests, and hardware callouts.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use checks::{CheckFinding, CheckInputs, run_all};
use course::Course;
use runs::{RecordReport, SampleRun, TestRun};

const THEORY: &str =
    "# Week 1 Theory - Objects\n\n## Part A - Objects\n\n### Concept 1 - Identity\n\nText.\n";

fn sample(kind: &str, shown: &str, output: &str) -> SampleRun {
    SampleRun {
        document: "drafts/theory.md".to_string(),
        line: 7,
        kind: kind.to_string(),
        code: "print(1)\n".to_string(),
        shown: Some(shown.to_string()),
        output: Some(output.to_string()),
        failed: false,
        varies: false,
    }
}

fn findings_for(theory: &str, samples: Vec<SampleRun>, tests: Vec<TestRun>) -> Vec<CheckFinding> {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let report = RecordReport {
        schema: runs::REPORT_SCHEMA,
        samples,
        tests,
        ..RecordReport::default()
    };
    let files = BTreeMap::from([("drafts/theory.md".to_string(), theory.as_bytes().to_vec())]);
    let inputs = CheckInputs::new(&course, files).with_report(report.to_json());
    run_all(&inputs)
        .into_iter()
        .find(|r| r.check == "replay")
        .expect("a replay report")
        .findings
}

fn findings(samples: Vec<SampleRun>) -> Vec<CheckFinding> {
    findings_for(THEORY, samples, Vec::new())
}

#[test]
fn a_shown_output_that_differs_from_its_run_is_a_finding() {
    let found = findings(vec![sample("script", "4\n", "5\n")]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].document, "theory");
    assert_eq!(found[0].section, "Concept 1 - Identity");
    assert!(
        found[0]
            .what
            .contains("line 7: the shown output differs from the run (its line 1 differs)"),
        "{found:?}"
    );
}

#[test]
fn a_matching_output_passes() {
    assert_eq!(findings(vec![sample("script", "4\n\n", "4\n")]), []);
}

#[test]
fn an_error_may_show_only_the_end_of_its_traceback_and_any_path() {
    let real = "start\nTraceback (most recent call last):\n  File \"/work/2/app.py\", line 3, in <module>\n    \
main()\n  File \"/work/2/app.py\", line 2, in main\n    1 / 0\nZeroDivisionError: division by zero\n";
    for shown in [
        "start\nZeroDivisionError: division by zero\n",
        "start\nTraceback (most recent call last):\n  File \".../app.py\", line 2, in main\n    1 / 0\n\
ZeroDivisionError: division by zero\n",
    ] {
        assert_eq!(findings(vec![sample("script", shown, real)]), [], "{shown}");
    }
    let wrong = "start\nValueError: division by zero\n";
    assert_eq!(findings(vec![sample("script", wrong, real)]).len(), 1);
}

#[test]
fn varying_output_masks_its_digits_and_pytest_progress_never_counts() {
    let mut timing = sample("script", "took 12 ms\n", "took 7 ms\n");
    timing.varies = true;
    let pytest = sample(
        "command",
        "test_x.py ..\n2 passed\n",
        "test_x.py ..   [100%]\n2 passed\n",
    );
    assert_eq!(findings(vec![timing, pytest]), []);
    let exact = sample("script", "took 12 ms\n", "took 7 ms\n");
    assert_eq!(
        findings(vec![exact]).len(),
        1,
        "without the words, digits count"
    );
}

#[test]
fn a_sessions_last_output_may_wait_for_a_folded_answer() {
    let theory = format!(
        "{THEORY}\n```python\n>>> x = 2\n>>> x * 21\n```\n\nWhat prints?\n\n> [!answer]- Answer\n> 42\n"
    );
    let mut session = sample(
        "session",
        ">>> x = 2\n>>> x * 21\n",
        ">>> x = 2\n>>> x * 21\n42\n",
    );
    session.line = 9;
    assert_eq!(findings_for(&theory, vec![session.clone()], Vec::new()), []);
    assert_eq!(
        findings_for(THEORY, vec![session], Vec::new()).len(),
        1,
        "with no answer showing 42, it is a finding"
    );
}

#[test]
fn a_sample_that_never_ran_or_fails_with_nothing_shown_is_a_finding() {
    let mut never = sample("script", "1\n", "");
    never.output = None;
    let mut fails = sample("script", "", "boom\n");
    fails.shown = None;
    fails.failed = true;
    fails.line = 20;
    let found = findings(vec![never, fails]);
    assert!(
        found[0]
            .what
            .contains("line 7: the sample never ran to its end"),
        "{found:?}"
    );
    assert!(
        found[0].what.contains("line 20: the sample fails"),
        "{found:?}"
    );
}

#[test]
fn a_failing_or_slow_given_test_is_a_finding_on_the_practical() {
    let test = |file: &str, exit_code: i32, timed_out: bool| TestRun {
        file: file.to_string(),
        exit_code,
        output: String::new(),
        timed_out,
    };
    let found = findings_for(
        THEORY,
        Vec::new(),
        vec![
            test("code/tests/test_a.py", 0, false),
            test("code/tests/test_b.py", 1, false),
            test("code/tests/test_c.py", 124, true),
        ],
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].document, "practical");
    assert!(
        found[0]
            .what
            .contains("code/tests/test_b.py fails on the reference build")
    );
    assert!(
        found[0]
            .what
            .contains("code/tests/test_c.py runs past its time")
    );
    assert!(!found[0].what.contains("test_a"));
}

#[test]
fn output_in_a_hardware_callout_shows_no_numbers() {
    let theory = format!(
        "{THEORY}\n> [!hardware] Needs a GPU\n> ```python\n> print(gpu())\n> ```\n> ```text\n> took 3.2 s\n> ```\n"
    );
    let found = findings_for(&theory, Vec::new(), Vec::new());
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0]
            .what
            .contains("output in a hardware callout shows numbers")
    );
    let words = theory.replace("took 3.2 s", "took a few seconds");
    assert_eq!(findings_for(&words, Vec::new(), Vec::new()), []);
}

#[test]
fn a_runnable_block_or_given_test_with_no_run_is_a_finding() {
    let theory = "# Week 1 Theory - Objects\n\n## Part A - Objects\n\n### Concept 1 - Identity\n\n\
```python\nprint(1)\n```\n\n> [!hardware] On a GPU\n> ```python\n> print(2)\n> ```\n";
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let files = BTreeMap::from([
        ("drafts/theory.md".to_string(), theory.as_bytes().to_vec()),
        (
            "code/tests/test_load.py".to_string(),
            b"def test_load(): pass\n".to_vec(),
        ),
    ]);
    for report in [Vec::new(), b"{\"schema\": 1, \"samples\": []}".to_vec()] {
        let inputs = CheckInputs::new(&course, files.clone()).with_report(report);
        let found = run_all(&inputs)
            .into_iter()
            .find(|r| r.check == "replay")
            .expect("a replay report")
            .findings;
        let all: String = found.iter().map(|f| f.what.clone()).collect();
        assert!(all.contains("line 7: the sample has no run"), "{all}");
        assert!(
            all.contains("the given test code/tests/test_load.py has no run"),
            "{all}"
        );
        assert!(
            !all.contains("line 12"),
            "a hardware sample never runs: {all}"
        );
    }
}

//! A whole package is recorded: its given tests, every runnable document sample, and each web link once per version.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::sync::Arc;

use course::Course;
use runs::{RecordReport, Runs, SampleKind};
use testkit::{FakeLab, FakeLinks};

fn course() -> (testkit::TempDir, Course) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    (dir, course)
}

/// A package snapshot: a main.py and the given drafts.
fn snapshot(drafts: &[(&str, &str)]) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::from([("code/main.py".to_string(), b"print(6)\n".to_vec())]);
    for (path, text) in drafts {
        files.insert((*path).to_string(), text.as_bytes().to_vec());
    }
    files
}

const HARDWARE: &str = "# Theory\n\n### On a GPU\n\n\
> [!hardware] Needs a GPU\n\
> ```python\n\
> import torch\n\
> print(torch.cuda.device_count())\n\
> ```\n\
> ```text\n\
> 1\n\
> ```\n\n\
> [!answer]- Answer\n\
> ```python\n\
> >>> 1 + 1\n\
> 2\n\
> ```\n";

#[test]
fn a_needs_hardware_callout_never_runs() {
    let (_dir, course) = course();
    let runs = Runs::new(FakeLab::default());
    let report = runs
        .record_package(&course, &snapshot(&[("drafts/theory.md", HARDWARE)]))
        .expect("recorded");
    let kinds: Vec<&str> = report.samples.iter().map(|s| s.kind.as_str()).collect();
    assert_eq!(
        kinds,
        ["session"],
        "the GPU code is no sample; the answer's session is"
    );
    assert_eq!(report.samples[0].code, ">>> 1 + 1\n2\n");
    let specs = runs.lab().specs.lock().expect("specs");
    assert_eq!(
        specs.len(),
        2,
        "the code's recording and the answer's session ran"
    );
}

#[test]
fn samples_shown_outputs_commands_and_input_files_are_found() {
    let text = "## Part 1\n\n\
Run it:\n\n```python\nprint(2 + 2)\n```\n\nIt prints:\n\n```text\n4\n```\n\n\
### Session\n\n```python\n>>> x = 3\n>>> for i in range(x):\n...     print(i)\n...\n0\n1\n2\n```\n\n\
`numbers.csv` holds:\n\n```text\n1,2\n```\n\n\
Save this as `app.py`, then run `python app.py`:\n\n```python\nprint(open('numbers.csv').read())\n```\n\n\
```bash\nls\n```\n\n```text\nnot an output\n```\n";
    let found = runs::find(text);
    assert_eq!(found.samples.len(), 3, "{found:#?}");
    assert_eq!(found.samples[0].kind, SampleKind::Script);
    assert_eq!(found.samples[0].shown.as_deref(), Some("4\n"));
    assert_eq!(
        found.samples[1].kind,
        SampleKind::Session(vec![
            "x = 3\n".to_string(),
            "for i in range(x):\n    print(i)\n\n".to_string()
        ])
    );
    assert_eq!(found.samples[1].section, 2);
    assert_eq!(
        found.samples[2].kind,
        SampleKind::Command {
            file: "app.py".to_string(),
            command: "python app.py".to_string()
        }
    );
    assert_eq!(found.samples[2].shown, None, "a bash block came between");
    assert_eq!(found.inputs.len(), 1);
    assert_eq!(
        (found.inputs[0].name.as_str(), found.inputs[0].text.as_str()),
        ("numbers.csv", "1,2\n")
    );
}

#[test]
fn each_web_link_is_checked_once_per_version() {
    let (_dir, course) = course();
    let links = Arc::new(FakeLinks::default());
    let runs = Runs::with_links(FakeLab::default(), Box::new(Arc::clone(&links)));
    let theory = "# Theory\n\nRead [the docs](https://docs.python.org/3/) and \
https://peps.python.org/pep-0008/. Not `https://in.code/` either.\n\n\
```python\nurl = 'https://in.a.block/'\n```\n\nAgain: https://docs.python.org/3/\n";
    let mut files = snapshot(&[("drafts/theory.md", theory)]);
    let first = runs.record_package(&course, &files).expect("recorded");
    let asked = links.asked.lock().expect("asked").clone();
    assert_eq!(
        asked,
        [
            "https://docs.python.org/3/",
            "https://peps.python.org/pep-0008/"
        ]
    );
    assert!(first.links.values().all(|l| l.ok));
    files.insert(package::REPORT.to_string(), first.to_json());
    let second = runs.record_package(&course, &files).expect("recorded");
    assert_eq!(
        links.asked.lock().expect("asked").len(),
        2,
        "no link fetched again"
    );
    assert_eq!(second.links, first.links);
    assert_eq!(
        RecordReport::parse(&second.to_json()).map(|r| r.links),
        Some(first.links)
    );
}

#[test]
fn a_given_test_runs_with_pytest_within_the_labs_test_seconds() {
    let (_dir, course) = course();
    let runs = Runs::new(FakeLab::default());
    let mut files = snapshot(&[]);
    files.insert(
        "code/tests/test_main.py".to_string(),
        b"def test_x():\n    pass\n".to_vec(),
    );
    let report = runs.record_package(&course, &files).expect("recorded");
    assert_eq!(report.tests.len(), 1);
    assert_eq!(report.tests[0].file, "code/tests/test_main.py");
    let specs = runs.lab().specs.lock().expect("specs");
    let test = specs
        .iter()
        .find(|s| s.command.iter().any(|a| a.contains("pytest.main")))
        .expect("pytest ran");
    assert_eq!(test.seconds, course.lab().test_seconds);
    assert_eq!(
        test.command[..2],
        ["python", "-P"],
        "the lesson's folder never comes first on the path"
    );
    assert!(test.command.iter().all(|a| !a.starts_with("PYTHONPATH")));
    assert_eq!(
        test.command.last().map(String::as_str),
        Some("/code/tests/test_main.py")
    );
}

#[test]
fn a_saved_file_name_outside_the_work_folder_never_runs() {
    let (_dir, course) = course();
    let outside = testkit::TempDir::new("escape").expect("a temp folder");
    let escaped = outside.path().join("escaped.py");
    let theory = format!(
        "# Theory\n\nSave this as `{}`, then run `python escaped.py`:\n\n```python\nprint(1)\n```\n\n\
Save this as `../up.py`, then run `python ../up.py`:\n\n```python\nprint(2)\n```\n\n\
`../up.txt` holds:\n\n```text\nsecret\n```\n",
        escaped.display()
    );
    let runs = Runs::new(FakeLab::default());
    let report = runs
        .record_package(&course, &snapshot(&[("drafts/theory.md", &theory)]))
        .expect("recorded");
    assert!(
        !escaped.exists(),
        "nothing was written outside the lab's folders"
    );
    let samples: Vec<(&str, Option<&str>, bool)> = report
        .samples
        .iter()
        .map(|s| (s.kind.as_str(), s.output.as_deref(), s.failed))
        .collect();
    assert_eq!(samples, [("command", None, true), ("command", None, true)]);
    assert_eq!(
        runs.lab().specs.lock().expect("specs").len(),
        1,
        "only the code's recording ran"
    );
    assert!(
        runs::find(&theory).inputs.is_empty(),
        "../up.txt is no input"
    );
}

#[test]
fn a_named_input_right_after_code_is_never_its_output() {
    let found = runs::find(
        "## Part\n\n```python\nprint(open('a.txt').read())\n```\n\n`a.txt` holds:\n\n```text\nhi\n```\n\n```text\nnot shown either\n```\n",
    );
    assert_eq!(found.samples[0].shown, None);
    assert_eq!(found.inputs.len(), 1);
    assert_eq!(found.inputs[0].name, "a.txt");
}

#[test]
fn each_section_gets_only_its_own_input_files() {
    let (_dir, course) = course();
    let theory = "# Theory\n\n## A\n\n`a.txt` holds:\n\n```text\n1\n```\n\n\
Save this as `one.py`, then run `python one.py`:\n\n```python\nprint(1)\n```\n\n\
```python\nprint(2)\n```\n\n## B\n\n`b.txt` holds:\n\n```text\n2\n```\n\n```python\nprint(3)\n```\n";
    let runs = Runs::new(FakeLab::default());
    runs.record_package(&course, &snapshot(&[("drafts/theory.md", theory)]))
        .expect("recorded");
    let work = runs.lab().work.lock().expect("work").clone();
    assert_eq!(
        work,
        [
            vec![],
            vec!["a.txt".to_string(), "one.py".to_string()],
            vec!["2/a.txt".to_string(), "3/b.txt".to_string()],
        ],
        "the recording, the command with its section's file, then one folder per section"
    );
}

#[test]
fn a_link_in_two_documents_is_fetched_once() {
    let (_dir, course) = course();
    let links = Arc::new(FakeLinks::default());
    let runs = Runs::with_links(FakeLab::default(), Box::new(Arc::clone(&links)));
    let text = "# Doc\n\nSee https://docs.python.org/3/ for more.\n";
    runs.record_package(
        &course,
        &snapshot(&[("drafts/theory.md", text), ("drafts/practical.md", text)]),
    )
    .expect("recorded");
    assert_eq!(links.asked.lock().expect("asked").len(), 1);
}

#[test]
fn output_said_to_vary_is_marked() {
    let found = runs::find(
        "## A\n\n```python\nprint(time())\n```\n\nIt prints something like:\n\n```text\n0.12\n```\n\n\
```python\n>>> time()\n0.5\n```\n\nThe number will differ on your machine.\n\n```python\nprint(1)\n```\n\n```text\n1\n```\n",
    );
    let varies: Vec<bool> = found.samples.iter().map(|s| s.varies).collect();
    assert_eq!(varies, [true, true, false]);
}

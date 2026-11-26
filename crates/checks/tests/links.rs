//! The Links check: every wiki link and file reference resolves, and no web link is dead, by the repo's G4.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::fs;

use checks::{CheckFinding, CheckInputs, run_all};
use course::{Course, PackageId};
use serde_json::{Value, json};

/// The fixture course with P01 and P02, and P01's Theory in the prior folder.
fn course() -> testkit::TempDir {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let curriculum = dir.path().join("design/curriculum");
    let plan: Value =
        serde_json::from_str(&fs::read_to_string(curriculum.join("P01.json")).expect("P01"))
            .expect("JSON");
    let mut copy = plan.clone();
    copy["id"] = "P02".into();
    fs::write(curriculum.join("P02.json"), copy.to_string()).expect("a plan");
    let list = json!({"schema": 1, "packages": [
        {"id": "P01", "title": "One"}, {"id": "P02", "title": "Two"}
    ]});
    fs::write(curriculum.join("curriculum.json"), list.to_string()).expect("the curriculum");
    let prior = dir.path().join("design/prior/P01");
    fs::create_dir_all(&prior).expect("the prior folder");
    fs::write(
        prior.join("theory.md"),
        "# P01 Theory\n\n### Concept 1 - Sets\n\nA set. ^set-rule\n",
    )
    .expect("P01's Theory");
    dir
}

fn findings(theory: &str, report: &Value) -> Vec<CheckFinding> {
    let dir = course();
    let course = Course::open(dir.path()).expect("the course loads");
    let id = PackageId::parse(&course, "P02").expect("P02");
    let files = BTreeMap::from([
        ("drafts/theory.md".to_string(), theory.as_bytes().to_vec()),
        ("code/pictures/flow.svg".to_string(), b"<svg/>".to_vec()),
    ]);
    let inputs = CheckInputs::for_package(&course, &id, files)
        .with_report(serde_json::to_vec(report).expect("JSON"));
    run_all(&inputs)
        .into_iter()
        .find(|r| r.check == "links")
        .expect("a report")
        .findings
}

const THEORY: &str = "# P02 Theory\n\n### Concept 1 - Lists\n\n\
A list keeps order, as [[p01_theory#Concept 1 - sets|sets]] don't; see [[#Concept 1 - Lists]], \
[[p02_theory]], [[p01_theory#^set-rule]] and ![[flow.svg]].\n";

fn no_links() -> Value {
    json!({"schema": 1, "links": {}})
}

#[test]
fn links_that_resolve_are_not_findings() {
    assert_eq!(findings(THEORY, &no_links()), []);
}

#[test]
fn a_link_to_a_missing_file_or_heading_is_a_finding() {
    let broken = THEORY.replace(
        "and ![[flow.svg]]",
        "[[#Concept 9]], [[p01_theory#Concept 2 - Maps]], [[p03_theory]] and ![[gone.svg]]",
    );
    let found = findings(&broken, &no_links());
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].section, "Concept 1 - Lists");
    for expected in [
        "line 5: [[#Concept 9]]: no heading 'Concept 9' in p02_theory",
        "line 5: [[p01_theory#Concept 2 - Maps]]: no heading 'Concept 2 - Maps' in p01_theory",
        "line 5: [[p03_theory]]: no file 'p03_theory'",
        "line 5: ![[gone.svg]]: no file 'gone.svg'",
    ] {
        assert!(
            found[0].what.contains(expected),
            "no {expected:?} in {found:?}"
        );
    }
}

#[test]
fn a_dead_web_link_is_a_finding() {
    let theory = format!(
        "{THEORY}\nRead https://dead.example/a, https://shut.example/b and https://live.example/c.\n"
    );
    let report = json!({"schema": 1, "links": {
        "https://dead.example/a": {"status": 404, "ok": false},
        "https://shut.example/b": {"status": 403, "ok": false},
        "https://live.example/c": {"status": 200, "ok": true}
    }});
    let found = findings(&theory, &report);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0]
            .what
            .contains("line 7: dead link https://dead.example/a (status 404)"),
        "{found:?}"
    );
    assert!(!found[0].what.contains("shut.example"), "{found:?}");
}

#[test]
fn without_any_answer_no_web_link_is_judged() {
    let theory = format!("{THEORY}\nRead https://a.example and https://b.example.\n");
    let report = json!({"schema": 1, "links": {
        "https://a.example": {"status": 0, "ok": false},
        "https://b.example": {"status": 0, "ok": false}
    }});
    assert_eq!(findings(&theory, &report), []);
    let answered = json!({"schema": 1, "links": {
        "https://a.example": {"status": 0, "ok": false},
        "https://b.example": {"status": 200, "ok": true}
    }});
    let found = findings(&theory, &answered);
    assert!(
        found
            .iter()
            .any(|f| f.what.contains("dead link https://a.example (no answer)")),
        "{found:?}"
    );
}

#[test]
fn a_wiki_link_to_a_package_path_resolves() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let theory = "# Theory\n\n### Concept 1 - Flow\n\nSee [[code/pictures/flow.svg]] and [[code/pictures/gone.svg]].\n";
    let files = BTreeMap::from([
        ("drafts/theory.md".to_string(), theory.as_bytes().to_vec()),
        ("code/pictures/flow.svg".to_string(), b"<svg/>".to_vec()),
    ]);
    let found = run_all(&CheckInputs::new(&course, files))
        .into_iter()
        .find(|r| r.check == "links")
        .expect("a links report")
        .findings;
    let all: String = found.iter().map(|f| f.what.clone()).collect();
    assert!(!all.contains("flow.svg"), "{all}");
    assert!(all.contains("no file 'code/pictures/gone.svg'"), "{all}");
}

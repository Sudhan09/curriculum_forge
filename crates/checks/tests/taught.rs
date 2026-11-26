//! The Taught before used check: a term a later week first teaches is a finding, by the repo's G7.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::fs;

use checks::{CheckFinding, CheckInputs, run_all};
use course::{Course, PackageId};
use serde_json::{Value, json};

/// The fixture course with P01 to P03, and a topic index whose later weeks teach three terms.
fn course() -> testkit::TempDir {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let curriculum = dir.path().join("design/curriculum");
    let plan: Value =
        serde_json::from_str(&fs::read_to_string(curriculum.join("P01.json")).expect("P01"))
            .expect("JSON");
    for id in ["P02", "P03"] {
        let mut copy = plan.clone();
        copy["id"] = id.into();
        fs::write(curriculum.join(format!("{id}.json")), copy.to_string()).expect("a plan");
    }
    let list = json!({"schema": 1, "packages": [
        {"id": "P01", "title": "One"}, {"id": "P02", "title": "Two"}, {"id": "P03", "title": "Three"}
    ]});
    fs::write(curriculum.join("curriculum.json"), list.to_string()).expect("the curriculum");
    let prior = dir.path().join("design/prior");
    fs::create_dir_all(&prior).expect("the prior folder");
    let terms = json!({"schema": 1, "terms": [
        {"term": "closure", "week": "P01"},
        {"term": "pgvector", "week": "P02"},
        {"term": "asyncio.TaskGroup", "week": "P03"}
    ]});
    fs::write(prior.join("topics.json"), terms.to_string()).expect("the index");
    dir
}

fn findings(theory: &str, practical: &str) -> Vec<CheckFinding> {
    let dir = course();
    let course = Course::open(dir.path()).expect("the course loads");
    let id = PackageId::parse(&course, "P01").expect("P01");
    let files = BTreeMap::from([
        ("drafts/theory.md".to_string(), theory.as_bytes().to_vec()),
        (
            "drafts/practical.md".to_string(),
            practical.as_bytes().to_vec(),
        ),
    ]);
    run_all(&CheckInputs::for_package(&course, &id, files))
        .into_iter()
        .find(|r| r.check == "taught")
        .expect("a taught report")
        .findings
}

#[test]
fn a_term_used_before_it_is_taught_is_a_finding() {
    let found = findings(
        "# Theory\n\n## Part A\n\nStore vectors with `pgvector` and run tasks.\n",
        "# Practical\n\nUse a `closure` here.\n",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].document, "theory");
    assert!(
        found[0].what.contains("'pgvector' (taught P02)"),
        "{found:?}"
    );
}

#[test]
fn a_plain_word_counts_only_in_code_and_before_you_start_may_name_it() {
    let theory = "# Theory\n\n## Before you start\n\nLater you meet `pgvector` and asyncio.TaskGroup.\n\n\
## Part A\n\nA pgvector column, in prose, is a plain word.\n";
    assert_eq!(findings(theory, "# Practical\n"), []);
}

#[test]
fn the_practical_may_use_what_this_weeks_theory_shows() {
    let theory = "# Theory\n\n## Part A\n\nRun them in an asyncio.TaskGroup.\n";
    let practical =
        "# Practical\n\n```python\nasync with asyncio.TaskGroup() as tg:\n    pass\n```\n";
    let found = findings(theory, practical);
    assert_eq!(found.len(), 1, "only the Theory's own use: {found:?}");
    assert_eq!(found[0].document, "theory");
    let without = findings("# Theory\n", practical);
    assert_eq!(without.len(), 1);
    assert_eq!(without[0].document, "practical");
}

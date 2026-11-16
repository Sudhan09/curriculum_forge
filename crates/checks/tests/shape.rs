//! The Template shape check: the template's headings in order, a concept in every part, and each concept's shape.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use checks::{CheckFinding, CheckInputs, run_all};
use course::Course;

const CONCEPT: &str = "### Concept 1 - A task\n\nA task runs a coroutine.\n\n\
```python\nprint(1)\n```\n\nWhat does it print?\n\n\
<details><summary>Answer</summary>\n\nIt prints 1.\n\n</details>\n\n---\n";

/// A Theory that follows the template, with its concept text swapped in.
fn theory(concept: &str) -> String {
    format!(
        "# Week 3 Theory - Async basics\n\n## Why this week\n\nTasks matter.\n\n## Contents\n\n- Part A\n\n\
## Part A - Tasks\n\n{concept}\n## Put it together\n\nAll of it.\n\n## Self-test\n\nOne question.\n"
    )
}

fn findings(theory: &str) -> Vec<CheckFinding> {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let files = BTreeMap::from([("drafts/theory.md".to_string(), theory.as_bytes().to_vec())]);
    run_all(&CheckInputs::new(&course, files))
        .into_iter()
        .find(|r| r.check == "shape")
        .expect("a shape report")
        .findings
}

#[test]
fn a_missing_template_heading_is_a_finding() {
    let found = findings(&theory(CONCEPT).replace("## Contents\n", ""));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].document, "theory");
    assert!(
        found[0].what.contains("no '## Contents' heading"),
        "{found:?}"
    );
}

#[test]
fn a_theory_on_its_template_passes() {
    assert_eq!(findings(&theory(CONCEPT)), []);
}

#[test]
fn headings_out_of_order_are_a_finding() {
    let swapped = theory(CONCEPT)
        .replace("## Why this week\n", "## TEMP\n")
        .replace("## Contents\n", "## Why this week\n")
        .replace("## TEMP\n", "## Contents\n");
    let found = findings(&swapped);
    assert!(
        found[0]
            .what
            .contains("'## Contents' comes before '## Why this week'"),
        "{found:?}"
    );
}

#[test]
fn a_part_without_a_concept_is_a_finding() {
    let found = findings(&theory("Only prose here.\n"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].section, "Part A - Tasks");
    assert!(found[0].what.contains("the part has no concept"));
}

#[test]
fn a_concept_is_one_conversation_that_ends_on_one_question() {
    let code = "```python\nprint(1)\n```\n\n";
    let broken = CONCEPT
        .replace(
            "A task runs a coroutine.\n",
            &format!("#### Inside\n\n{}", code.repeat(3)),
        )
        .replace("What does it print?", "Here is the answer.")
        .replace("---\n", "---\n\nOne more thing.\n");
    let found = findings(&theory(&broken));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].section, "Concept 1 - A task");
    for problem in [
        "a heading inside it ('Inside')",
        "4 code blocks, more than its 3 ideas allow",
        "something comes after its closing answer",
        "no question right before its folded answer",
    ] {
        assert!(found[0].what.contains(problem), "{problem}: {found:?}");
    }
}

#[test]
fn a_concept_with_two_folded_answers_is_a_finding() {
    let twice = CONCEPT.replace(
        "---\n",
        "Again?\n\n<details><summary>Answer</summary>\n\nYes.\n\n</details>\n",
    );
    let found = findings(&theory(&twice));
    assert!(
        found[0]
            .what
            .contains("2 folded answers, not one closing question's"),
        "{found:?}"
    );
}

#[test]
fn a_heading_inside_a_code_block_is_no_heading() {
    let commented = CONCEPT.replace("print(1)", "# Contents\nprint(1)");
    assert_eq!(findings(&theory(&commented)), []);
}

/// The shape findings on an answer file, for a plan of the given kind.
fn answer_findings(answers: &str, kind: &str) -> Vec<CheckFinding> {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = course::PackageId::parse(&course, "P01").expect("P01");
    let mut plan = course.week_plan(&id).expect("P01's plan").clone();
    plan.kind = kind.to_string();
    let files = BTreeMap::from([("drafts/answers.md".to_string(), answers.as_bytes().to_vec())]);
    run_all(&CheckInputs::new(&course, files).with_plan(Some(&plan)))
        .into_iter()
        .find(|r| r.check == "shape")
        .expect("a shape report")
        .findings
}

#[test]
fn a_capstone_answer_file_has_its_own_headings() {
    let capstone = "# Week 16 Answers\n\n## Navigate answer keys\n\nKeys.\n\n## Break it debriefs\n\nDebriefs.\n\n\
## How these answers were checked\n\nRun.\n";
    assert_eq!(answer_findings(capstone, "capstone"), []);
    let found = answer_findings(capstone, "normal");
    assert!(
        found
            .iter()
            .any(|f| f.what.contains("no '## Interviewer notes' heading")),
        "{found:?}"
    );
    let found = answer_findings(&capstone.replace("## Break it debriefs\n", ""), "capstone");
    assert!(
        found
            .iter()
            .any(|f| f.what.contains("no '## Break it debriefs' heading")),
        "{found:?}"
    );
}

#[test]
fn the_plan_kind_is_part_of_shapes_rule_data() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = course::PackageId::parse(&course, "P01").expect("P01");
    let rule_data = |kind: &str| {
        let mut plan = course.week_plan(&id).expect("P01's plan").clone();
        plan.kind = kind.to_string();
        run_all(&CheckInputs::new(&course, BTreeMap::new()).with_plan(Some(&plan)))
            .into_iter()
            .find(|r| r.check == "shape")
            .expect("a shape report")
            .rule_data_hash
    };
    assert_ne!(rule_data("normal"), rule_data("capstone"));
}

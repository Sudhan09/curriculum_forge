//! The Plan coverage check: each plan item has a home in its document.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use checks::{CheckFinding, CheckInputs, run_all};
use course::{Course, PackageId};

const THEORY: &str = "# Week 1 Theory - Objects\n\n## Part A - Objects\n\n### Concept 1 - Identity\n\n\
Everything is an object with an identity from `id()`, a type from `type()`, and a value.\n\n\
### Concept 2 - Names\n\nNames are labels bound to objects; assignment binds and never copies.\n\n\
### Concept 3 - Dunders\n\n`len(x)`, `x == y`, `for`, `x[k]` and `with x` route to `__len__`, `__eq__`, \
`__iter__`, `__getitem__` and `__enter__`: dunder protocol dispatch.\n";

const PRACTICAL: &str = "# Week 1 Practical - Objects, sets\n\n## Round 2 - Debug round\n\n\
The set length is wrong after you add records.\n\n## Round 4 - Mock interview\n\n\
Why must `__eq__` and `__hash__` change together, and what breaks if they don't?\n\n## Ship\n\n\
The first CI run is green and completes in under 90 s; record the wall-clock from the Actions log.\n\n\
## Ready when\n\nExplain the object model: `is` vs `==`, `id()`, the `__eq__`/`__hash__` contract, verbally from \
memory with no notes.\n";

fn findings(theory: &str, practical: &str) -> Vec<CheckFinding> {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01");
    let files = BTreeMap::from([
        ("drafts/theory.md".to_string(), theory.as_bytes().to_vec()),
        (
            "drafts/practical.md".to_string(),
            practical.as_bytes().to_vec(),
        ),
    ]);
    let inputs = CheckInputs::new(&course, files).with_plan(course.week_plan(&id));
    run_all(&inputs)
        .into_iter()
        .find(|r| r.check == "coverage")
        .expect("a coverage report")
        .findings
}

#[test]
fn an_uncovered_defense_question_is_a_finding() {
    let without = PRACTICAL.replace(
        "Why must `__eq__` and `__hash__` change together, and what breaks if they don't?",
        "Walk the interviewer through your pipeline.",
    );
    let found = findings(THEORY, &without);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].document, "practical");
    assert!(
        found[0]
            .what
            .contains("no home for defense question 'Why must"),
        "{found:?}"
    );
}

#[test]
fn a_package_that_covers_its_plan_passes() {
    assert_eq!(findings(THEORY, PRACTICAL), []);
}

#[test]
fn every_uncovered_item_of_a_document_is_listed_in_one_finding() {
    let found = findings(
        "# Week 1 Theory - Objects\n\n## Part A - Other\n\nNothing planned.\n",
        PRACTICAL,
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].document, "theory");
    assert_eq!(
        found[0].what.matches("no home for concept").count(),
        3,
        "{found:?}"
    );
}

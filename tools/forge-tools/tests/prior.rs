//! The proof weeks' prior work: each earlier week's documents, reference source and contracts, never the target week.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use course::{Course, PackageId};
use forge_tools::import::import;
use forge_tools::prior::{import_prior, terms};

fn imported() -> testkit::TempDir {
    let course = testkit::TempDir::new("course").expect("a course folder");
    let weekly = testkit::fixtures_dir().join("repo-weekly");
    import(&weekly, course.path(), true).expect("the course import");
    let weeks = import_prior(
        &testkit::fixtures_dir().join("repo-packages"),
        &weekly.join("references"),
        course.path(),
    )
    .expect("the prior import");
    assert_eq!(weeks, 2, "W01 and W05 were accepted");
    course
}

#[test]
fn imported_prior_work_has_earlier_code_and_contracts_but_not_the_target_week() {
    let dir = imported();
    let course = Course::open(dir.path()).expect("the course loads");
    let w05 = PackageId::parse(&course, "W05").expect("W05");
    let prior = course.prior_for(&w05).expect("prior work");
    let weeks: Vec<&str> = prior.weeks.iter().map(|w| w.id.as_str()).collect();
    assert_eq!(weeks, vec!["W01"], "never W05 itself");
    let w01 = &prior.weeks[0];
    assert!(w01.documents["theory"].contains("Accepted theory text for W01"));
    assert_eq!(w01.documents.len(), 3);
    assert!(w01.code.contains_key("src/lib.py"));
    assert!(w01.code.contains_key("pyproject.toml"));
    assert!(
        !w01.code
            .keys()
            .any(|p| p.starts_with("venv/") || p.ends_with(".csv")),
        "environments and data stay out: {:?}",
        w01.code.keys().collect::<Vec<_>>()
    );
    assert!(!w01.contracts.is_empty(), "the contracts W01 hands on");
    assert!(!prior.terms.is_empty());
    assert!(prior.terms.iter().all(|t| t.week == "W01"));

    let first = PackageId::parse(&course, "W01").expect("W01");
    assert!(
        course
            .prior_for(&first)
            .expect("prior work")
            .weeks
            .is_empty()
    );
}

#[test]
fn the_term_index_reads_code_spans_and_technical_names() {
    let found = terms(
        "Use `asyncio.gather` or a TaskGroup with return_exceptions, cap MAX_RETRIES, call gather() in plain words; identity (id()); SDKs vary.",
    );
    for term in [
        "asyncio.gather",
        "TaskGroup",
        "return_exceptions",
        "MAX_RETRIES",
        "gather()",
    ] {
        assert!(
            found.iter().any(|t| t == term),
            "{term} missing from {found:?}"
        );
    }
    for word in ["plain", "words", "SDKs", "Use"] {
        assert!(
            !found.iter().any(|t| t == word),
            "{word} is not a term: {found:?}"
        );
    }
}

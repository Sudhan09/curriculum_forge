//! The proof weeks' prior work: each earlier week's documents, reference source and contracts, never the target week.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use course::{Course, PackageId};
use forge_tools::import::import;
use forge_tools::prior::{import_prior, terms};

fn imported() -> testkit::TempDir {
    let course = testkit::TempDir::new("course").expect("a course folder");
    let weekly = testkit::fixtures_dir().join("repo-weekly");
    import(
        &weekly,
        &weekly.join("templates/study_master"),
        course.path(),
        true,
    )
    .expect("the course import");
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

/// The prior import's error for a copy of the packages folder after a change to it.
fn prior_error(change: impl Fn(&std::path::Path)) -> String {
    let course = testkit::TempDir::new("course").expect("a course folder");
    let weekly = testkit::fixtures_dir().join("repo-weekly");
    import(
        &weekly,
        &weekly.join("templates/study_master"),
        course.path(),
        true,
    )
    .expect("the course import");
    let packages = testkit::TempDir::new("packages").expect("a packages folder");
    testkit::copy_tree(
        &testkit::fixtures_dir().join("repo-packages"),
        packages.path(),
    )
    .expect("copy the packages");
    change(packages.path());
    match import_prior(packages.path(), &weekly.join("references"), course.path()) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("the prior import went ahead"),
    }
}

#[test]
fn a_document_for_another_week_or_not_text_is_refused() {
    let error = prior_error(|packages| {
        std::fs::copy(
            packages.join("w05/week05_theory.md"),
            packages.join("w01/week05_theory.md"),
        )
        .expect("put W05's theory in W01");
    });
    assert!(
        error.contains("week05_theory.md") && error.contains("week01"),
        "{error}"
    );
    let error = prior_error(|packages| {
        std::fs::write(packages.join("w01/week01_theory.md"), [0x23, 0xff, 0x0a])
            .expect("break it");
    });
    assert!(error.contains("UTF-8"), "{error}");
}

#[test]
fn an_unchanged_prior_import_writes_nothing() {
    use std::os::unix::fs::MetadataExt;
    let dir = imported();
    let prior = dir.path().join("design/prior");
    let before = std::fs::metadata(&prior).expect("the prior folder").ino();
    let weekly = testkit::fixtures_dir().join("repo-weekly");
    import_prior(
        &testkit::fixtures_dir().join("repo-packages"),
        &weekly.join("references"),
        dir.path(),
    )
    .expect("the second prior import");
    assert_eq!(
        std::fs::metadata(&prior).expect("the prior folder").ino(),
        before
    );
    assert!(!dir.path().join(".prior-new").exists());
}

#[test]
fn a_second_folder_for_one_week_is_refused() {
    let error = prior_error(|packages| {
        testkit::copy_tree(&packages.join("w01"), &packages.join("W01")).expect("copy w01 to W01");
    });
    assert!(error.contains("second folder"), "{error}");
}

#[test]
fn a_linked_prior_file_is_replaced_even_when_its_bytes_match() {
    let dir = imported();
    let prior = dir.path().join("design/prior/W01");
    let theory = prior.join("theory.md");
    let copy = dir.path().join("theory-copy.md");
    std::fs::copy(&theory, &copy).expect("copy the theory");
    std::fs::remove_file(&theory).expect("drop the theory");
    std::os::unix::fs::symlink(&copy, &theory).expect("link it");
    let weekly = testkit::fixtures_dir().join("repo-weekly");
    import_prior(
        &testkit::fixtures_dir().join("repo-packages"),
        &weekly.join("references"),
        dir.path(),
    )
    .expect("the prior import");
    let kind = std::fs::symlink_metadata(&theory)
        .expect("the theory")
        .file_type();
    assert!(kind.is_file(), "a plain file again");
}

#[test]
fn a_linked_prior_folder_is_replaced_even_when_its_files_match() {
    let dir = imported();
    let prior = dir.path().join("design/prior");
    let copy = dir.path().join("prior-copy");
    std::fs::rename(&prior, &copy).expect("move the prior work");
    std::os::unix::fs::symlink(&copy, &prior).expect("link it back");
    let weekly = testkit::fixtures_dir().join("repo-weekly");
    import_prior(
        &testkit::fixtures_dir().join("repo-packages"),
        &weekly.join("references"),
        dir.path(),
    )
    .expect("the prior import");
    let kind = std::fs::symlink_metadata(&prior)
        .expect("the prior folder")
        .file_type();
    assert!(kind.is_dir(), "a plain folder again");
}

//! Loading a course checks every part once; a bad file stops the load and names itself.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;

use course::{Course, CourseError, PackageId};

fn data_error_names(result: Result<Course, CourseError>, file: &str, reason: &str) {
    match result {
        Err(CourseError::Data {
            file: named,
            reason: why,
        }) => {
            assert!(
                named.ends_with(file),
                "the error names {} instead of {file}",
                named.display()
            );
            assert!(
                why.contains(reason),
                "the reason {why:?} doesn't mention {reason:?}"
            );
        }
        other => panic!("a bad {file} loaded: {other:?}"),
    }
}

#[test]
fn loading_the_fixture_course_checks_every_part() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    assert_eq!(course.settings().name, "Course mini");
    assert!(!course.settings().proof);
    assert_eq!(course.settings().line_targets.answers, 15);
    let p01 = PackageId::parse(&course, "P01").expect("P01 is in the curriculum");
    let plan = course.week_plan(&p01).expect("P01 has a plan");
    assert_eq!(plan.concepts.len(), 3);
    for kind in course::DOCUMENT_KINDS {
        assert!(
            course.template(kind).is_some_and(|t| !t.is_empty()),
            "no {kind} template"
        );
    }
    assert!(course.tone().contains("Short sentences"));
    assert!(course.lab().images["python"].contains("@sha256:"));
    assert_eq!(course.lab().network, "none");
}

#[test]
fn an_unknown_package_id_is_refused() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    match PackageId::parse(&course, "P99") {
        Err(CourseError::UnknownPackage { id }) => assert_eq!(id, "P99"),
        other => panic!("P99 was accepted: {other:?}"),
    }
}

#[test]
fn a_malformed_course_file_names_the_file_and_reason() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    fs::write(dir.path().join("course.json"), "{ not json").expect("break course.json");
    data_error_names(
        Course::open(dir.path()),
        "course.json",
        "key must be a string",
    );
}

#[test]
fn an_unknown_field_is_refused() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let file = dir.path().join("design/curriculum/P01.json");
    let text = fs::read_to_string(&file).expect("read the plan");
    fs::write(
        &file,
        text.replacen("\"schema\": 1,", "\"schema\": 1, \"surprise\": true,", 1),
    )
    .expect("add a field");
    data_error_names(Course::open(dir.path()), "P01.json", "unknown field");
}

#[test]
fn an_image_without_a_digest_is_refused() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let file = dir.path().join("design/labs/lab.json");
    let text = fs::read_to_string(&file).expect("read the lab");
    let unpinned = text
        .split("@sha256:")
        .next()
        .expect("the image name")
        .to_string()
        + "\" }, \"run_seconds\": 120, \"test_seconds\": 600, \"memory_mb\": 512, \"network\": \"none\" }";
    fs::write(&file, unpinned).expect("unpin the image");
    data_error_names(Course::open(dir.path()), "lab.json", "not pinned");
}

#[test]
fn a_lab_with_a_network_is_refused() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let file = dir.path().join("design/labs/lab.json");
    let text = fs::read_to_string(&file).expect("read the lab");
    fs::write(
        &file,
        text.replace("\"network\": \"none\"", "\"network\": \"host\""),
    )
    .expect("open the network");
    data_error_names(Course::open(dir.path()), "lab.json", "not allowed");
}

#[test]
fn a_curriculum_entry_without_its_plan_is_refused() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    fs::remove_file(dir.path().join("design/curriculum/P01.json")).expect("remove the plan");
    data_error_names(Course::open(dir.path()), "P01.json", "No such file");
}

#[test]
fn a_missing_template_is_refused() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    fs::remove_file(dir.path().join("design/templates/answers.md")).expect("remove a template");
    data_error_names(Course::open(dir.path()), "answers.md", "No such file");
}

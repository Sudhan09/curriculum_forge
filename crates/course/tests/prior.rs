//! Prior work gives a package only the weeks before it, and never reads the target week's own folder.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;
use std::path::Path;

use course::{Course, CourseError, PackageId};
use serde_json::{Value, json};

/// A copy of the fixture course with three packages, P01 to P03, in that order.
fn three_weeks() -> testkit::TempDir {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let curriculum = dir.path().join("design/curriculum");
    let plan: Value = serde_json::from_str(
        &fs::read_to_string(curriculum.join("P01.json")).expect("read P01's plan"),
    )
    .expect("JSON");
    for id in ["P02", "P03"] {
        let mut copy = plan.clone();
        copy["id"] = id.into();
        fs::write(curriculum.join(format!("{id}.json")), copy.to_string()).expect("write a plan");
    }
    let list = json!({"schema": 1, "packages": [
        {"id": "P01", "title": "One"}, {"id": "P02", "title": "Two"}, {"id": "P03", "title": "Three"}
    ]});
    fs::write(curriculum.join("curriculum.json"), list.to_string()).expect("write the curriculum");
    dir
}

fn write(path: &Path, text: &str) {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).expect("make the folder");
    }
    fs::write(path, text).expect("write");
}

/// Prior work for P01 and P02, and a term index naming all three weeks.
fn with_prior(dir: &Path) {
    let prior = dir.join("design/prior");
    for id in ["P01", "P02"] {
        write(
            &prior.join(id).join("theory.md"),
            &format!("# {id} Theory\n"),
        );
        write(
            &prior.join(id).join("code/lib.py"),
            &format!("WEEK = \"{id}\"\n"),
        );
        write(
            &prior.join(id).join("contracts.json"),
            &json!({"schema": 1, "contracts": [
                {"package": format!("pkg_{id}"), "built_in": id, "contract": "run()"}
            ]})
            .to_string(),
        );
    }
    write(
        &prior.join("topics.json"),
        &json!({"schema": 1, "terms": [
            {"term": "closure", "week": "P01"},
            {"term": "httpx", "week": "P02"},
            {"term": "pgvector", "week": "P03"}
        ]})
        .to_string(),
    );
}

fn id(course: &Course, name: &str) -> PackageId {
    PackageId::parse(course, name).expect("a curriculum id")
}

#[test]
fn prior_work_excludes_the_target_week() {
    let dir = three_weeks();
    with_prior(dir.path());
    let course = Course::open(dir.path()).expect("the course loads");
    let prior = course.prior_for(&id(&course, "P02")).expect("prior work");
    let weeks: Vec<&str> = prior.weeks.iter().map(|w| w.id.as_str()).collect();
    assert_eq!(weeks, vec!["P01"]);
    assert_eq!(prior.weeks[0].documents["theory"], "# P01 Theory\n");
    assert_eq!(prior.weeks[0].code["lib.py"], b"WEEK = \"P01\"\n".to_vec());
    assert_eq!(prior.weeks[0].contracts[0].package, "pkg_P01");
    let terms: Vec<&str> = prior.terms.iter().map(|t| t.term.as_str()).collect();
    assert_eq!(terms, vec!["closure"], "only terms taught before P02");

    let later = course.prior_for(&id(&course, "P03")).expect("prior work");
    assert_eq!(later.weeks.len(), 2);
    assert_eq!(later.terms.len(), 2);
    let first = course.prior_for(&id(&course, "P01")).expect("prior work");
    assert!(first.weeks.is_empty() && first.terms.is_empty());
}

#[test]
fn the_target_weeks_own_folder_is_never_read() {
    let dir = three_weeks();
    with_prior(dir.path());
    write(
        &dir.path().join("design/prior/P02/contracts.json"),
        "not JSON at all",
    );
    let course = Course::open(dir.path()).expect("the course loads");
    assert!(
        course.prior_for(&id(&course, "P02")).is_ok(),
        "P02's own broken folder is never opened"
    );
    assert!(matches!(
        course.prior_for(&id(&course, "P03")),
        Err(CourseError::Data { .. })
    ));
}

#[test]
fn a_course_without_prior_work_gives_none() {
    let dir = three_weeks();
    let course = Course::open(dir.path()).expect("the course loads");
    assert_eq!(
        course.prior_for(&id(&course, "P03")).expect("prior work"),
        course::PriorWork::default()
    );
}

#[test]
fn a_prior_folder_outside_the_curriculum_is_refused() {
    let dir = three_weeks();
    with_prior(dir.path());
    write(&dir.path().join("design/prior/W99/theory.md"), "# Lost\n");
    match Course::open(dir.path()) {
        Err(CourseError::Data { file, reason }) => {
            assert!(file.ends_with("W99"));
            assert!(reason.contains("not in the curriculum"));
        }
        other => panic!("a stray prior week loaded: {other:?}"),
    }
}

#[test]
fn prior_work_never_follows_a_link() {
    let dir = three_weeks();
    with_prior(dir.path());
    let prior = dir.path().join("design/prior");
    fs::remove_dir_all(prior.join("P01")).expect("drop P01's folder");
    std::os::unix::fs::symlink(prior.join("P02"), prior.join("P01")).expect("link P01 to P02");
    let course = Course::open(dir.path()).expect("the course loads");
    assert!(
        matches!(
            course.prior_for(&id(&course, "P02")),
            Err(CourseError::Data { .. })
        ),
        "P02 never reads its own text through P01's link"
    );

    let dir = three_weeks();
    with_prior(dir.path());
    let outside = dir.path().join("outside.py");
    write(&outside, "SECRET = 1\n");
    let code = dir.path().join("design/prior/P01/code");
    std::os::unix::fs::symlink(&outside, code.join("leak.py")).expect("link a code file out");
    let course = Course::open(dir.path()).expect("the course loads");
    assert!(matches!(
        course.prior_for(&id(&course, "P02")),
        Err(CourseError::Data { .. })
    ));
}

#[test]
fn prior_work_for_an_id_outside_this_course_is_refused() {
    let other = three_weeks();
    let other_course = Course::open(other.path()).expect("the other course loads");
    let foreign = id(&other_course, "P03");
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the course loads");
    assert!(matches!(
        course.prior_for(&foreign),
        Err(CourseError::UnknownPackage { .. })
    ));
}

#[test]
fn terms_after_are_those_a_later_week_first_teaches() {
    let dir = three_weeks();
    with_prior(dir.path());
    let course = Course::open(dir.path()).expect("the course loads");
    let later = course.terms_after(&id(&course, "P02")).expect("the index");
    let terms: Vec<(&str, &str)> = later
        .iter()
        .map(|t| (t.term.as_str(), t.week.as_str()))
        .collect();
    assert_eq!(terms, [("pgvector", "P03")]);
    assert!(
        course
            .terms_after(&id(&course, "P03"))
            .expect("the index")
            .is_empty()
    );
}

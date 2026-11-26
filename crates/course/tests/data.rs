//! The course's templates, tone lint, picture map, lab and profile are each checked at load.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;
use std::path::Path;

use course::{Course, CourseError, PackageId};
use serde_json::Value;

const DIGEST: &str = "@sha256:ac25e5afbfdb4a94ff99cc24b0345719210133144481480bcba6085efa36a341";

/// Changes one JSON file of the fixture course and loads it.
fn load_with(file: &str, change: impl Fn(&mut Value)) -> Result<Course, CourseError> {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let path = dir.path().join(file);
    let mut value: Value =
        serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("JSON");
    change(&mut value);
    fs::write(&path, value.to_string()).expect("write");
    Course::open(dir.path())
}

fn refused(result: Result<Course, CourseError>, file: &str, reason: &str) {
    match result {
        Err(CourseError::Data {
            file: named,
            reason: why,
        }) => {
            assert!(Path::new(&named).ends_with(file), "{}", named.display());
            assert!(why.contains(reason), "{why:?} doesn't mention {reason:?}");
        }
        other => panic!("a bad {file} loaded: {other:?}"),
    }
}

#[test]
fn an_unpinned_lab_image_is_a_course_data_error() {
    refused(
        load_with("design/labs/lab.json", |lab| {
            lab["services"]["postgres"] = serde_json::json!({"image": "docker.io/library/postgres:16", "network": "internal"});
        }),
        "lab.json",
        "postgres",
    );
}

#[test]
fn a_pinned_service_on_the_lab_network_loads() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let path = dir.path().join("design/labs/lab.json");
    let mut lab: Value =
        serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("JSON");
    lab["services"]["postgres"] = serde_json::json!({
        "image": format!("docker.io/library/postgres:16{DIGEST}"),
        "network": "internal"
    });
    fs::write(&path, lab.to_string()).expect("write");
    let course = Course::open(dir.path()).expect("the course loads");
    assert_eq!(course.lab().services["postgres"].network, "internal");
    assert_eq!(course.lab().devices, vec!["cpu"]);
}

#[test]
fn a_service_with_internet_is_refused() {
    refused(
        load_with("design/labs/lab.json", |lab| {
            lab["services"]["llama"] = serde_json::json!({
                "image": format!("ghcr.io/ggml-org/llama.cpp:server{DIGEST}"),
                "network": "bridge"
            });
        }),
        "lab.json",
        "never reaches the internet",
    );
}

#[test]
fn the_profile_loads_and_a_bad_one_is_refused() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the course loads");
    let profile = &course.settings().profile;
    assert_eq!(profile.computer.os, "linux");
    assert!(profile.hours_per_week > 0);
    refused(
        load_with("course.json", |c| {
            c["profile"]["computer"]["os"] = "plan9".into()
        }),
        "course.json",
        "os plan9",
    );
    refused(
        load_with("course.json", |c| c["profile"]["hours_per_week"] = 0.into()),
        "course.json",
        "hours_per_week",
    );
}

#[test]
fn the_tone_lint_loads_and_a_bad_rule_is_refused() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the course loads");
    assert!(course.tone_lint().iter().any(|r| r.id == "em_dash"));
    refused(
        load_with("design/tone/lint.json", |t| {
            t["rules"][0]["kind"] = "vibes".into()
        }),
        "lint.json",
        "kind vibes",
    );
    refused(
        load_with("design/tone/lint.json", |t| {
            t["rules"][1]["id"] = t["rules"][0]["id"].clone();
        }),
        "lint.json",
        "listed twice",
    );
    refused(
        load_with("design/tone/lint.json", |t| {
            t["rules"][1]["patterns"][0] = "delv(e".into();
        }),
        "lint.json",
        "rule ai_vocabulary has a pattern that doesn't compile: delv(e",
    );
}

/// A map with one topic for P01, its Theory's main type first and one helper.
fn one_topic(m: &mut Value) {
    m["topics"] = serde_json::json!([{
        "package": "P01", "topic": "P01.1 Doubling a number", "theory": ["P01", "P03"], "practical": ["P01"]
    }]);
}

#[test]
fn the_picture_map_loads_with_its_main_and_helper_types() {
    let course = load_with("design/visualizations/map.json", one_topic).expect("the course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    let topics = course.pictures(&id);
    assert_eq!(topics.len(), 1);
    assert_eq!(topics[0].theory[0], "P01", "the main type comes first");
}

#[test]
fn a_bad_picture_map_is_refused() {
    let map = "design/visualizations/map.json";
    refused(
        load_with(map, |m| {
            one_topic(m);
            m["topics"][0]["theory"] = serde_json::json!(["P01", "P03", "P05"]);
        }),
        "map.json",
        "at most one helper",
    );
    refused(
        load_with(map, |m| {
            one_topic(m);
            m["topics"][0]["practical"] = serde_json::json!(["P27"]);
        }),
        "map.json",
        "P27",
    );
    refused(
        load_with(map, |m| {
            one_topic(m);
            m["topics"][0]["practical"] = serde_json::json!(["P26"]);
        }),
        "map.json",
        "never listed",
    );
    refused(
        load_with(map, |m| {
            one_topic(m);
            m["topics"][0]["package"] = "W99".into();
        }),
        "map.json",
        "not in the curriculum",
    );
}

#[test]
fn every_template_is_loaded_and_needs_its_title() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the course loads");
    for kind in course::TEMPLATES {
        assert!(course.template(kind).is_some(), "no {kind} template");
    }
    fs::write(
        dir.path().join("design/templates/build-ship.md"),
        "Round 2 without a title\n",
    )
    .expect("break the template");
    match Course::open(dir.path()) {
        Err(CourseError::Data { file, reason }) => {
            assert!(file.ends_with("build-ship.md"));
            assert!(reason.contains("# title"));
        }
        other => panic!("a template without a title loaded: {other:?}"),
    }
}

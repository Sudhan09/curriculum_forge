//! The lab image: the course's pinned Python image with the test tools and every tool the weeks so far name.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;

use course::{Course, PackageId};
use forge_tools::lab::{pin, recipe};
use serde_json::Value;

/// The fixture course with a second week, P02, whose plan lists these tools.
fn two_weeks(tools: &[&str]) -> (testkit::TempDir, Course) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let plans = dir.path().join("design/curriculum");
    let mut plan: Value =
        serde_json::from_str(&fs::read_to_string(plans.join("P01.json")).expect("P01's plan"))
            .expect("P01's plan is JSON");
    plan["id"] = "P02".into();
    plan["tools"] = tools.iter().map(|t| Value::from(*t)).collect();
    fs::write(plans.join("P02.json"), plan.to_string()).expect("P02's plan");
    fs::write(
        plans.join("curriculum.json"),
        r#"{"schema": 1, "packages": [{"id": "P01", "title": "Double"}, {"id": "P02", "title": "Halve"}]}"#,
    )
    .expect("the curriculum");
    let course = Course::open(dir.path()).expect("the course loads");
    (dir, course)
}

#[test]
fn the_lab_image_holds_the_weeks_tools_and_refuses_a_clash() {
    let (_dir, course) = two_weeks(&["numpy==2.5.3", "httpx==0.28.1"]);
    let p01 = PackageId::parse(&course, "P01").expect("P01");
    let p02 = PackageId::parse(&course, "P02").expect("P02");
    let base = &course.lab().images["python"];
    assert_eq!(
        recipe(&course, &p01).expect("P01's recipe"),
        format!(
            "FROM {base}\nENV PIP_DISABLE_PIP_VERSION_CHECK=1\nRUN pip install --no-cache-dir --only-binary=:all: \
             httpx==0.28.1 pytest==9.2.0 pytest-asyncio==1.4.1 tenacity==9.1.4\n"
        ),
        "only the weeks up to P01, one line per library"
    );
    assert!(
        recipe(&course, &p02)
            .expect("P02's recipe")
            .contains("httpx==0.28.1 numpy==2.5.3 pytest==9.2.0"),
        "a library two weeks pin alike is installed once"
    );

    let (_dir, clash) = two_weeks(&["httpx==0.27.0"]);
    let p02 = PackageId::parse(&clash, "P02").expect("P02");
    let error = recipe(&clash, &p02)
        .expect_err("two versions of httpx")
        .to_string();
    assert!(
        error.contains("httpx==0.28.1") && error.contains("httpx==0.27.0"),
        "{error}"
    );

    let (_dir, loose) = two_weeks(&["numpy"]);
    let p02 = PackageId::parse(&loose, "P02").expect("P02");
    let error = recipe(&loose, &p02)
        .expect_err("an unpinned tool")
        .to_string();
    assert!(
        error.contains("P02's tool numpy isn't pinned to one version"),
        "{error}"
    );
}

#[test]
fn pinning_the_built_image_changes_only_the_labs_python_image() {
    let (dir, course) = two_weeks(&[]);
    let before = course.lab().clone();
    let image = format!("localhost/forge-lab:p02@sha256:{}", "d".repeat(64));
    pin(dir.path(), &image).expect("the lab is pinned");
    let after = Course::open(dir.path())
        .expect("the course loads")
        .lab()
        .clone();
    assert_eq!(after.images["python"], image);
    assert_eq!(after.services.len(), before.services.len());
    assert_eq!(after.run_seconds, before.run_seconds);
    assert_eq!(after.network, before.network);
}

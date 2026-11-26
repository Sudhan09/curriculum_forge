//! A compiled week plan loads with every field the repo engine wrote, and a broken one names its problem.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;
use std::path::Path;

use course::{BandEntry, Course, CourseError, PackageId};
use serde_json::Value;

fn plan_file(dir: &Path) -> std::path::PathBuf {
    dir.join("design/curriculum/P01.json")
}

/// Changes the fixture plan's JSON and loads the course.
fn load_with(change: impl Fn(&mut Value)) -> Result<Course, CourseError> {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let file = plan_file(dir.path());
    let mut plan: Value =
        serde_json::from_str(&fs::read_to_string(&file).expect("read the plan")).expect("JSON");
    change(&mut plan);
    fs::write(&file, plan.to_string()).expect("write the plan");
    Course::open(dir.path())
}

fn refused(result: Result<Course, CourseError>, reason: &str) {
    match result {
        Err(CourseError::Data { file, reason: why }) => {
            assert!(file.ends_with("P01.json"), "{}", file.display());
            assert!(why.contains(reason), "{why:?} doesn't mention {reason:?}");
        }
        other => panic!("a broken plan loaded: {other:?}"),
    }
}

#[test]
fn a_compiled_week_plan_loads_with_every_field() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    let plan = course.week_plan(&id).expect("P01 has a plan");
    assert_eq!(plan.kind, "normal");
    assert_eq!(plan.program, "canonical");
    assert!(
        plan.objective.text.contains("Python"),
        "{}",
        plan.objective.text
    );
    assert_eq!(plan.days.len(), 2);
    assert_eq!(plan.days[0].weekday, "Mon");
    assert!(plan.concepts.iter().all(|c| c.status == "taught"));
    match &plan.bands["theory"] {
        BandEntry::Band(band) => assert!(band.min <= band.max),
        BandEntry::Words(_) => panic!("theory is a whole band"),
    }
    assert!(matches!(plan.bands["theory_max"], BandEntry::Words(4000)));
    assert!(plan.tools.as_ref().is_some_and(|t| !t.is_empty()));
    for (name, list) in [
        ("builds", &plan.builds),
        ("notes", &plan.notes),
        ("bugs", &plan.bugs),
        ("defense_questions", &plan.defense_questions),
        ("measured", &plan.measured),
        ("reps", &plan.reps),
        ("weekend", &plan.weekend),
        ("threads", &plan.threads),
        ("ordering", &plan.ordering),
    ] {
        assert!(!list.is_empty(), "{name} is empty");
    }
    assert!(plan.checkpoint["criteria"].is_array());
    assert!(plan.interview["mock"]["text"].is_string());
    assert_eq!(plan.contracts.len(), 1, "contracts out");
    assert_eq!(plan.contracts_called.len(), 1, "contracts in");
    assert!(plan.continuity.is_some());
    assert!(plan.toolbox.is_some());
}

#[test]
fn an_unknown_plan_kind_is_refused() {
    refused(load_with(|p| p["kind"] = "holiday".into()), "kind holiday");
}

#[test]
fn a_concept_on_a_day_the_plan_lacks_is_refused() {
    refused(
        load_with(|p| p["concepts"][0]["day"] = "99".into()),
        "day 99",
    );
}

#[test]
fn an_unknown_concept_status_is_refused() {
    refused(
        load_with(|p| p["concepts"][0]["status"] = "skimmed".into()),
        "status skimmed",
    );
}

#[test]
fn a_band_with_min_above_max_is_refused() {
    refused(
        load_with(|p| {
            p["bands"]["theory"]["min"] = 5000.into();
            p["bands"]["theory"]["max"] = 100.into();
        }),
        "band theory",
    );
}

#[test]
fn a_day_listed_twice_is_refused() {
    refused(
        load_with(|p| {
            let first = p["days"][0].clone();
            if let Some(days) = p["days"].as_array_mut() {
                days.push(first);
            }
        }),
        "listed twice",
    );
}

#[test]
fn a_plan_without_its_objective_is_refused() {
    refused(
        load_with(|p| {
            if let Some(plan) = p.as_object_mut() {
                plan.remove("objective");
            }
        }),
        "objective",
    );
}

#[test]
fn plan_lists_hold_objects_on_the_plans_days() {
    refused(
        load_with(|p| p["builds"] = serde_json::json!([false])),
        "builds",
    );
    refused(load_with(|p| p["bugs"] = serde_json::json!([42])), "bugs");
    refused(load_with(|p| p["checkpoint"] = Value::Null), "checkpoint");
    refused(
        load_with(|p| {
            p["builds"] = serde_json::json!([{"day": "99", "status": "taught", "text": "x"}])
        }),
        "day 99",
    );
}

#[test]
fn an_unsafe_package_id_is_refused() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let list = dir.path().join("design/curriculum/curriculum.json");
    fs::write(
        &list,
        r#"{"schema": 1, "packages": [{"id": "../P01", "title": "Escape"}]}"#,
    )
    .expect("write the curriculum");
    match Course::open(dir.path()) {
        Err(CourseError::Data { reason, .. }) => assert!(reason.contains("../P01"), "{reason}"),
        other => panic!("an unsafe id loaded: {other:?}"),
    }
}

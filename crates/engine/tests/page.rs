//! The page before delivery: a visualization the map asks for that the documents lack is fixed like any finding.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;

use course::{Course, PackageId};
use engine::Outcome;
use package::Package;
use serde_json::json;
use testkit::{FakeLab, TempDir};

mod watch;

use watch::{Fixture, Watching, run};

#[test]
fn a_missing_visualization_blocks_delivery() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let map = json!({"schema": 1, "topics": [
        {"package": "P01", "topic": "P01.1 Doubling a number", "theory": ["P03"], "practical": []}
    ]});
    fs::write(
        dir.path().join("design/visualizations/map.json"),
        map.to_string(),
    )
    .expect("the map");
    let course = Course::open(dir.path()).expect("the course loads");
    let id = PackageId::parse(&course, "P01").expect("P01");
    Package::open(&course, &id)
        .expect("open P01")
        .request()
        .expect("the learner asks");
    let f = Fixture {
        _dir: dir,
        desk_dir: TempDir::new("desk").expect("a desk folder"),
        course,
        id,
        desk: Watching::default(),
    };
    let outcome = run(&f, FakeLab::default());
    assert!(!matches!(outcome, Outcome::Delivered(_)), "{outcome:?}");
    let repair = f
        .desk
        .seen
        .lock()
        .expect("the watch list")
        .iter()
        .find(|p| p.ticket.role == "repair")
        .cloned()
        .expect("the missing picture went to a repair");
    assert!(
        repair.inputs["conditions.json"].contains("lacks the P03 visualization"),
        "{}",
        repair.inputs["conditions.json"]
    );
    let seen = f.desk.seen.lock().expect("the watch list");
    for role in ["write-code", "write-theory", "write-practical", "repair"] {
        let job = seen
            .iter()
            .find(|p| p.ticket.role == role)
            .expect("the job ran");
        let pictures: serde_json::Value =
            serde_json::from_str(&job.inputs["pictures.json"]).expect("the pictures are JSON");
        assert_eq!(pictures["topics"][0]["number"], "P01.1", "{role}");
        assert_eq!(pictures["topics"][0]["theory"][0], "P03", "{role}");
        assert_eq!(pictures["types"]["P02"]["reads"][0]["role"], "state");
    }
    assert!(
        seen.iter()
            .filter(|p| p.ticket.role == "write-answers")
            .all(|p| !p.inputs.contains_key("pictures.json")),
        "the Answers carry no pictures"
    );
}

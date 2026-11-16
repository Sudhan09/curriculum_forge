//! A package's page draws each visualization block from its recorded run and matches the visualization map.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::fs;

use course::{Course, PackageId};
use serde_json::{Value, json};

/// The fixture course, its map asking P01's Theory for these types.
fn course(theory: &[&str]) -> (testkit::TempDir, Course, PackageId) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let map = json!({"schema": 1, "topics": [
        {"package": "P01", "topic": "P01.1 Doubling a number", "theory": theory, "practical": []}
    ]});
    fs::write(
        dir.path().join("design/visualizations/map.json"),
        map.to_string(),
    )
    .expect("the map");
    let course = Course::open(dir.path()).expect("the course loads");
    let id = PackageId::parse(&course, "P01").expect("P01");
    (dir, course, id)
}

/// One recorded run of code/main.py whose steps record these values.
fn runs(values: Value) -> BTreeMap<String, Vec<u8>> {
    let run = json!({
        "schema": 1, "recording_id": "a".repeat(64), "code_file": "code/main.py", "code_hash": "b".repeat(64),
        "entry": "code/main.py", "image_digest": format!("sha256:{}", "c".repeat(64)), "output": "6\n",
        "exit_code": 0, "truncated": false,
        "steps": [{"event": "line", "file": "main.py", "line": 1, "function": "<module>", "values": values}]
    });
    BTreeMap::from([(
        format!("runs/{}.json", "a".repeat(64)),
        run.to_string().into_bytes(),
    )])
}

fn block(entry: &Value) -> String {
    format!("```visualization\n{entry}\n```\n")
}

fn documents(theory: &str, practical: &str) -> BTreeMap<String, String> {
    BTreeMap::from([
        (
            "theory".to_string(),
            format!("# Theory\n\nText.\n\n{theory}"),
        ),
        (
            "practical".to_string(),
            format!("# Practical\n\n{practical}"),
        ),
        (
            "answers".to_string(),
            "# Answers\n\nIt prints 6.\n".to_string(),
        ),
    ])
}

fn findings(result: Result<package::VerifiedPage, Vec<page::PageFinding>>) -> Vec<String> {
    result
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|f| f.0)
        .collect()
}

#[test]
fn verify_finds_a_missing_visualization() {
    let (_dir, course, id) = course(&["P03"]);
    let found = findings(page::build_package(
        &course,
        Some(&id),
        &documents("", ""),
        &runs(json!({})),
    ));
    assert_eq!(
        found,
        [
            "the theory document lacks the P03 visualization the visualization map names for P01.1 Doubling a number"
        ]
    );
}

#[test]
fn a_drawn_visualization_becomes_a_figure_with_its_run_embedded_as_json() {
    let (_dir, course, id) = course(&["P04"]);
    let entry = json!({"type": "P04", "recording": "code/main.py", "values": {"capacity": "3", "used": "in_use"}});
    let page = page::build_package(
        &course,
        Some(&id),
        &documents(&block(&entry), ""),
        &runs(json!({"in_use": 1, "note": "</script><script>alert(1)</script>"})),
    )
    .expect("the page verifies");
    let html = String::from_utf8(page.into_bytes()).expect("UTF-8");
    assert!(html.contains("<figure class=\"visualization\" data-entry=\"0\"></figure>"));
    assert!(!html.contains("```visualization"));
    let start =
        html.find("id=\"forge-data\">").expect("the data block") + "id=\"forge-data\">".len();
    let end = start + html[start..].find("</script>").expect("its end");
    let data: Value = serde_json::from_str(&html[start..end]).expect("the data is JSON");
    assert_eq!(data["entries"][0]["type"], "P04");
    assert_eq!(
        data["runs"]["code/main.py"]["steps"][0]["values"]["in_use"],
        1
    );
    assert!(
        !html[start..end].contains('<'),
        "no tag can close the data block early"
    );
    assert_eq!(html.matches("<script>").count(), 1, "one script runs");
}

#[test]
fn every_visualization_must_name_a_drawn_type_a_recorded_run_and_values_it_records() {
    let (_dir, course, id) = course(&["P26"]);
    let theory = [
        json!({"type": "P26", "recording": "code/main.py"}),
        json!({"type": "P01", "recording": "code/main.py"}),
        json!({"type": "P26", "recording": "code/other.py"}),
        json!({"type": "P04", "recording": "code/main.py", "values": {"capacity": "limit", "used": "in_use"}}),
    ]
    .iter()
    .map(block)
    .collect::<String>()
        + "```visualization\nnot json\n```\n";
    let found = findings(page::build_package(
        &course,
        Some(&id),
        &documents(&theory, ""),
        &runs(json!({"in_use": 1})),
    ));
    assert_eq!(
        found,
        [
            "visualization 2 in the theory document is P01, which the page can't draw yet",
            "visualization 3 in the theory document names recording code/other.py, which the package hasn't recorded",
            "visualization 4 in the theory document reads limit, which recording code/main.py never records",
            "visualization 5 in the theory document isn't valid: it needs JSON with a type and a recording",
        ]
    );
}

#[test]
fn every_practical_part_carries_its_flow_map() {
    let (_dir, course, id) = course(&["P26"]);
    let flow = block(&json!({"type": "P26", "recording": "code/main.py"}));
    let practical = format!(
        "## Part A - Read\n\n{flow}\n## Part B - Write\n\nNo map here.\n\n## Part reference notes\n\nNotes.\n"
    );
    let found = findings(page::build_package(
        &course,
        Some(&id),
        &documents(&flow, &practical),
        &runs(json!({})),
    ));
    assert_eq!(
        found,
        ["the practical document's Part B - Write lacks its P26 flow map"]
    );
}

#[test]
fn the_drawn_types_are_the_ones_the_script_registers() {
    let dispatch = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../web/src/dispatch.ts"
    ))
    .expect("the script's dispatch");
    let mut registered: Vec<&str> = dispatch
        .lines()
        .filter_map(|line| line.trim().strip_prefix("[\"")?.split('"').next())
        .collect();
    registered.sort_unstable();
    assert_eq!(registered, page::DRAWN);
}

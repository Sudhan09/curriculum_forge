//! The browser tests' page: built from the fixture course with planted dangers and one drawn flow map.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use course::{Course, PackageId};
use serde_json::json;

/// Where the browser tests read the page from.
const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../web/tests/fixtures/page.html"
);

fn browser_page() -> String {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01");
    let step = |event: &str, function: &str, line: u32, values: serde_json::Value| json!({"event": event, "file": "main.py", "line": line, "function": function, "values": values});
    let mut returned = step("return", "double", 2, json!({"x": 3}));
    returned["returned"] = json!(6);
    let run = json!({
        "schema": 1, "recording_id": "a".repeat(64), "code_file": "code/main.py", "code_hash": "b".repeat(64),
        "entry": "code/main.py", "image_digest": format!("sha256:{}", "c".repeat(64)), "output": "6\n",
        "exit_code": 0, "truncated": false,
        "steps": [step("call", "double", 1, json!({"x": 3})), returned]
    });
    let runs = BTreeMap::from([(
        format!("runs/{}.json", "a".repeat(64)),
        run.to_string().into_bytes(),
    )]);
    let theory = "# Theory\n\n<script>window.planted = true</script>\n\n<img src=\"https://example.com/x.png\">\n\n\
![a chart](https://example.com/y.png)\n\n```visualization\n{\"type\": \"P26\", \"recording\": \"code/main.py\"}\n```\n";
    let documents = BTreeMap::from([
        ("theory".to_string(), theory.to_string()),
        (
            "practical".to_string(),
            "# Practical\n\nRun `double(3)`.\n".to_string(),
        ),
        (
            "answers".to_string(),
            "# Answers\n\nIt prints 6.\n".to_string(),
        ),
    ]);
    let page =
        page::build_package(&course, Some(&id), &documents, &runs).expect("the page verifies");
    String::from_utf8(page.into_bytes()).expect("UTF-8")
}

#[test]
fn the_browser_fixture_page_is_current() {
    let fresh = browser_page();
    if std::env::var("FORGE_WRITE_PAGE").is_ok_and(|v| v == "1") {
        std::fs::write(FIXTURE, &fresh).expect("write the fixture page");
    }
    let committed = std::fs::read_to_string(FIXTURE).unwrap_or_default();
    assert!(
        committed == fresh,
        "web/tests/fixtures/page.html is stale; run FORGE_WRITE_PAGE=1 cargo test -p page --test browser_page"
    );
}

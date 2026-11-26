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
            "the theory document lacks the P03 visualization the visualization map names for P01.1 Doubling a number, in a block naming topic P01.1"
        ]
    );
}

#[test]
fn a_drawn_visualization_becomes_a_figure_with_its_run_embedded_as_json() {
    let (_dir, course, id) = course(&["P04"]);
    let entry = json!({"type": "P04", "recording": "code/main.py", "topic": "P01.1", "values": {"capacity": "3", "used": "in_use"}});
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
        json!({"type": "P26", "recording": "code/main.py", "topic": "P01.1"}),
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
    let flow = block(&json!({"type": "P26", "recording": "code/main.py", "topic": "P01.1"}));
    let practical = format!(
        "## Part A - Read\n\n{flow}\n## Part B - Write\n\nNo map here.\n\n## Part A - Read\n\nThe same title again.\n\n## Part reference notes\n\nNotes.\n"
    );
    let found = findings(page::build_package(
        &course,
        Some(&id),
        &documents(&flow, &practical),
        &runs(json!({})),
    ));
    assert_eq!(
        found,
        [
            "the practical document's Part B - Write lacks its P26 flow map",
            "the practical document's Part A - Read lacks its P26 flow map",
        ],
        "a second part with the same title needs its own flow map"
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

/// The fixture course as it is, whose map lists no topics.
fn no_map() -> (testkit::TempDir, Course, PackageId) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the course loads");
    let id = PackageId::parse(&course, "P01").expect("P01");
    (dir, course, id)
}

/// One run of an entry whose steps are these, numbered by its recording id.
fn run_file(entry: &str, id: char, steps: Value) -> (String, Vec<u8>) {
    let run = json!({
        "schema": 1, "recording_id": id.to_string().repeat(64), "code_file": entry, "code_hash": "b".repeat(64),
        "entry": entry, "image_digest": format!("sha256:{}", "c".repeat(64)), "output": "6\n",
        "exit_code": 0, "truncated": false, "steps": steps
    });
    (
        format!("runs/{}.json", id.to_string().repeat(64)),
        run.to_string().into_bytes(),
    )
}

fn step(function: &str, call: u64, values: Value) -> Value {
    json!({"event": "line", "file": "main.py", "line": 1, "function": function, "call": call, "values": values})
}

fn html(result: Result<package::VerifiedPage, Vec<page::PageFinding>>) -> String {
    String::from_utf8(result.expect("the page verifies").into_bytes()).expect("UTF-8")
}

#[test]
fn a_folded_answer_stays_folded_whether_a_callout_or_bare_details() {
    let (_dir, course, id) = no_map();
    let answers = "# Answers\n\n> [!success]- Answer\n> It prints **6**.\n\n> [!info] Read first\n> Plain note.\n\n\
                   > > [!tip]- Hint\n> > Look at `double`.\n\n\
                   <details><summary>Answer</summary>\n\nIt prints 7.\n\n</details>\n\n<details open onclick=x>Shown</details>\n\n\
                   > [!success]- Answer\n> <span title=\"</details>\">x</span> secret\n";
    let mut docs = documents("", "");
    docs.insert("answers".to_string(), answers.to_string());
    let page = html(page::build_package(
        &course,
        Some(&id),
        &docs,
        &BTreeMap::new(),
    ));
    assert!(
        page.contains(
            "<details><summary>Answer</summary>\n<p>It prints <strong>6</strong>.</p>\n</details>"
        ),
        "{page}"
    );
    assert!(page.contains("<details open><summary>Read first</summary>"));
    assert!(page.contains("<details><summary>Hint</summary>"));
    assert!(!page.contains("[!success]"));
    assert!(
        page.contains("<details><summary>Answer</summary>\n<p>It prints 7.</p>\n</details>"),
        "{page}"
    );
    assert!(
        page.contains("&lt;span title=&quot;&lt;/details&gt;"),
        "a fold tag inside another tag stays text: {page}"
    );
    assert!(
        page.contains("&lt;details open onclick=x&gt;Shown"),
        "a tag with attributes stays text"
    );
}

#[test]
fn a_fold_tag_inside_other_markup_stays_text() {
    let (_dir, course, id) = no_map();
    let page_of = |answers: String| {
        let mut docs = documents("", "");
        docs.insert("answers".to_string(), answers);
        html(page::build_package(
            &course,
            Some(&id),
            &docs,
            &BTreeMap::new(),
        ))
    };
    let folds = "# Answers\n\n> [!success]- Answer\n> It prints 6.\n\n\
                 <details><summary>Answer</summary>\n\nIt prints 7.\n\n</details>\n\n";
    let tricks = "> [!success]- Answer\n> <span title=\"> </details>\">x</span> secret\n\n\
                  <div title=\"a\n</details>\n\">x</div>\n\n<!-- </details> -->\n\n\
                  text <!-- </details> --> more\n\n<textarea>\n</details>\n</textarea>\n";
    let plain = page_of(folds.to_string());
    let tricked = page_of(format!("{folds}{tricks}"));
    assert_eq!(
        tricked.matches("</details>").count(),
        plain.matches("</details>").count() + 1,
        "only the second callout's own fold closes: {tricked}"
    );
    for text in [
        "&lt;span title=&quot;&gt; &lt;/details&gt;&quot;&gt;",
        "&lt;div title=&quot;a\n&lt;/details&gt;",
        "&lt;!-- &lt;/details&gt; --&gt;",
        "&lt;textarea&gt;\n&lt;/details&gt;",
    ] {
        assert!(tricked.contains(text), "{text} stays text: {tricked}");
    }
}

#[test]
fn each_type_is_held_to_the_roles_it_reads_within_one_call() {
    let (_dir, course, id) = no_map();
    let runs: BTreeMap<String, Vec<u8>> = [run_file(
        "code/main.py",
        'a',
        json!([
            step("Pool.run", 1, json!({"limit": 2})),
            step("helper", 2, json!({"in_use": 1, "state": "odd"})),
            step("Pool.run", 3, json!({"in_use": 0})),
            step("Breaker.run", 4, json!({"state": "closed"})),
        ]),
    )]
    .into();
    let theory = [
        json!({"type": "P02", "recording": "code/main.py", "values": {"state": 5}}),
        json!({"type": "P02", "recording": "code/main.py", "values": {"colour": "c"}}),
        json!({"type": "P04", "recording": "code/main.py", "values": {"capacity": "limit"}}),
        json!({"type": "P04", "recording": "code/main.py", "values": {"capacity": "limit", "used": "in_use"}}),
        json!({"type": "P19", "recording": "code/main.py"}),
        json!({"type": "P02", "recording": "code/main.py", "function": "Breaker.run"}),
        json!({"type": "P02", "recording": "code/main.py", "values": {"state": "state", "event": "in_use"}}),
        json!({"type": "P26", "recording": "code/main.py", "title": "x"}),
    ]
    .iter()
    .map(block)
    .collect::<String>();
    let found = findings(page::build_package(
        &course,
        Some(&id),
        &documents(&theory, ""),
        &runs,
    ));
    assert_eq!(
        found,
        [
            "visualization 1 in the theory document's state must be text: a recorded value's name",
            "visualization 2 in the theory document gives P02 a role colour, which it doesn't read",
            "visualization 3 in the theory document must name the value that holds P04's used or free units",
            "visualization 4 in the theory document reads in_use, which recording code/main.py never records in the call of Pool.run it draws",
            "visualization 5 in the theory document reads vectors, which recording code/main.py never records",
            "visualization 8 in the theory document has a field title, which a visualization block doesn't take",
        ],
        "a P02 naming no function reads the first call that records state, here helper's, so its event is found there"
    );
}

#[test]
fn each_map_topic_needs_a_block_naming_it() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let map = json!({"schema": 1, "topics": [
        {"package": "P01", "topic": "P01.1 Doubling", "theory": ["P04"], "practical": []},
        {"package": "P01", "topic": "P01.2 Halving", "theory": ["P04"], "practical": []}
    ]});
    fs::write(
        dir.path().join("design/visualizations/map.json"),
        map.to_string(),
    )
    .expect("the map");
    let course = Course::open(dir.path()).expect("the course loads");
    let id = PackageId::parse(&course, "P01").expect("P01");
    let theory = [
        json!({"type": "P04", "recording": "code/main.py", "topic": "P01.1", "values": {"capacity": "3", "used": "in_use"}}),
        json!({"type": "P04", "recording": "code/main.py", "topic": "P09.9", "values": {"capacity": "3", "used": "in_use"}}),
    ]
    .iter()
    .map(block)
    .collect::<String>();
    let found = findings(page::build_package(
        &course,
        Some(&id),
        &documents(&theory, ""),
        &runs(json!({"in_use": 1})),
    ));
    assert_eq!(
        found,
        [
            "visualization 2 in the theory document names topic P09.9, which the visualization map doesn't list for P01",
            "the theory document lacks the P04 visualization the visualization map names for P01.2 Halving, in a block naming topic P01.2",
        ]
    );
}

#[test]
fn a_run_the_page_cant_pick_or_show_exactly_is_a_finding() {
    let (_dir, course, id) = no_map();
    let twice: BTreeMap<String, Vec<u8>> = [
        run_file("code/main.py", 'a', json!([step("f", 1, json!({}))])),
        run_file("code/main.py", 'd', json!([step("f", 1, json!({}))])),
        run_file(
            "code/big.py",
            'e',
            json!([step("f", 1, json!({"stamp": 9_007_199_254_740_993_u64}))]),
        ),
    ]
    .into();
    let theory = [
        json!({"type": "P26", "recording": "code/main.py"}),
        json!({"type": "P26", "recording": "code/big.py"}),
        json!({"type": "P03", "recording": "code/big.py"}),
    ]
    .iter()
    .map(block)
    .collect::<String>();
    let found = findings(page::build_package(
        &course,
        Some(&id),
        &documents(&theory, ""),
        &twice,
    ));
    assert_eq!(
        found,
        [
            "visualization 1 in the theory document names recording code/main.py, which the package recorded 2 times, so the page can't tell which run it means",
            "recording code/big.py holds the whole number 9007199254740993, which the page can't show exactly; keep numbers past 9007199254740991 out of the run a picture reads",
        ]
    );
}

#[test]
fn a_fixed_capacity_still_needs_its_count_recorded_and_written_as_text() {
    let (_dir, course, id) = no_map();
    let theory = [
        json!({"type": "P04", "recording": "code/main.py", "values": {"capacity": "3", "used": "3"}}),
        json!({"type": "P04", "recording": "code/main.py", "values": {"capacity": 3, "used": "in_use"}}),
        json!({"type": "P04", "recording": "code/main.py", "values": {"capacity": "3", "used": "in_use"}}),
    ]
    .iter()
    .map(block)
    .collect::<String>();
    let found = findings(page::build_package(
        &course,
        Some(&id),
        &documents(&theory, ""),
        &runs(json!({"in_use": 1})),
    ));
    assert_eq!(
        found,
        [
            "visualization 1 in the theory document reads 3, which recording code/main.py never records",
            "visualization 2 in the theory document's capacity must be text: a recorded value's name, or a fixed number written as text, such as \"3\"",
        ]
    );
}

#[test]
fn a_whole_number_past_what_a_double_holds_is_read_from_the_runs_text() {
    let (_dir, course, id) = no_map();
    let raw = format!(
        "{{\"schema\": 1, \"recording_id\": \"{a}\", \"code_file\": \"code/main.py\", \"code_hash\": \"{b}\", \
         \"entry\": \"code/main.py\", \"image_digest\": \"sha256:{c}\", \"output\": \"1e30 -5\\n\", \"exit_code\": 0, \
         \"truncated\": false, \"steps\": [{{\"event\": \"line\", \"line\": 1, \"function\": \"f\", \
         \"values\": {{\"huge\": 100000000000000000001, \"small\": -5, \"real\": 1e30, \"word\": \"99999999999999999999\"}}}}]}}",
        a = "a".repeat(64),
        b = "b".repeat(64),
        c = "c".repeat(64)
    );
    let runs = BTreeMap::from([("runs/a.json".to_string(), raw.into_bytes())]);
    let theory = block(&json!({"type": "P26", "recording": "code/main.py"}));
    let found = findings(page::build_package(
        &course,
        Some(&id),
        &documents(&theory, ""),
        &runs,
    ));
    assert_eq!(
        found,
        [
            "recording code/main.py holds the whole number 100000000000000000001, which the page can't show exactly; keep numbers past 9007199254740991 out of the run a picture reads"
        ]
    );
}

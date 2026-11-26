//! The reading page escapes raw HTML, carries its policy, and loads nothing from outside.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use course::Course;

fn documents(theory: &str) -> BTreeMap<String, String> {
    BTreeMap::from([
        ("theory".to_string(), theory.to_string()),
        (
            "practical".to_string(),
            "# Practical\n\nRun `double(3)`.\n".to_string(),
        ),
        (
            "answers".to_string(),
            "# Answers\n\nIt prints 6.\n".to_string(),
        ),
    ])
}

fn course() -> (testkit::TempDir, Course) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    (dir, course)
}

#[test]
fn build_escapes_raw_html_and_sets_the_policy() {
    let (_dir, course) = course();
    let theory =
        "# Theory\n\n<script>alert(1)</script>\n\nText with <img src=x onerror=alert(2)> inside.\n";
    let page = page::build(&course, &documents(theory)).expect("the page verifies");
    let html = String::from_utf8(page.into_bytes()).expect("UTF-8");
    assert!(
        html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"),
        "raw HTML must show as text"
    );
    assert!(!html.contains("<script>alert(1)"));
    assert!(!html.contains("<img"));
    assert!(html.contains(&format!(
        "http-equiv=\"Content-Security-Policy\" content=\"{}\"",
        page::policy()
    )));
    assert!(page::policy().starts_with("default-src 'none'; script-src 'sha256-"));
    assert_eq!(
        html.matches("<script").count(),
        2,
        "the shipped script and its data"
    );
    assert_eq!(
        html.matches("<script>").count(),
        1,
        "only the shipped script runs"
    );
    assert_eq!(
        html.matches("<script type=\"application/json\" id=\"forge-data\">")
            .count(),
        1
    );
}

#[test]
fn markdown_images_never_load() {
    let (_dir, course) = course();
    let page = page::build(
        &course,
        &documents("# Theory\n\n![a chart](https://example.com/chart.png)\n"),
    )
    .expect("the page verifies");
    let html = String::from_utf8(page.into_bytes()).expect("UTF-8");
    assert!(!html.contains("example.com/chart.png"));
    assert!(html.contains("a chart"));
}

#[test]
fn verify_finds_a_missing_policy_and_an_outside_script() {
    let docs = documents("# Theory\n");
    let findings = page::verify(
        "<html><script src=\"https://cdn.example.com/x.js\"></script></html>",
        &docs,
    );
    let text: Vec<_> = findings.iter().map(|f| f.0.as_str()).collect();
    assert!(text.iter().any(|t| t.contains("content security policy")));
    assert!(text.iter().any(|t| t.contains(" src=")));
}

#[test]
fn a_missing_document_fails_the_page() {
    let (_dir, course) = course();
    let mut docs = documents("# Theory\n");
    docs.remove("answers");
    let findings = page::build(&course, &docs).expect_err("the page must not verify");
    assert!(findings.iter().any(|f| f.0.contains("answers")));
}

#[test]
fn teaching_text_about_css_never_blocks_the_page() {
    let (_dir, course) = course();
    let theory = "# Theory\n\nCSS can load files with `url(x.png)`.\n\n```css\n@import \"base.css\";\nbody { background: url(bg.png); }\n```\n";
    page::build(&course, &documents(theory)).expect("escaped teaching text is not a style");
}

#[test]
fn verify_finds_an_outside_load_inside_a_style_element() {
    let docs = documents("# Theory\n");
    let findings = page::verify(
        "<html><style>@import \"https://cdn.example.com/x.css\";</style></html>",
        &docs,
    );
    assert!(findings.iter().any(|f| f.0.contains("styles load")));
}

#[test]
fn a_wiki_link_becomes_a_link_to_its_heading() {
    let (_dir, course) = course();
    let documents = BTreeMap::from([
        (
            "theory".to_string(),
            "# Theory\n\n### Concept 1 - Sets\n\nA set.\n".to_string(),
        ),
        (
            "practical".to_string(),
            "# Practical\n\n## Round 0 - The brief\n\n[[#round-0---the-brief|Round 0: The brief]]\n\n\
| Part | Theory |\n| --- | --- |\n| 1 | [[week01_theory#Concept 1 - Sets|Concept 1]] |\n\n\
See [[week01_answers#Bug 1|Bug 1 debrief]] and `[[not a link]]`.\n"
                .to_string(),
        ),
        (
            "answers".to_string(),
            "# Answers\n\n### Bug 1\n\nFixed.\n".to_string(),
        ),
    ]);
    let page = page::build(&course, &documents).expect("the page verifies");
    let html = String::from_utf8(page.into_bytes()).expect("UTF-8");
    assert!(
        html.contains("<h3 id=\"theory-concept-1---sets\">"),
        "{html}"
    );
    assert!(html.contains("<a href=\"#theory-concept-1---sets\">Concept 1</a>"));
    assert!(html.contains("<a href=\"#practical-round-0---the-brief\">Round 0: The brief</a>"));
    assert!(html.contains("<a href=\"#answers-bug-1\">Bug 1 debrief</a>"));
    assert!(
        html.contains("<code>[[not a link]]</code>"),
        "code keeps its text"
    );
    assert_eq!(
        html.matches("<td>").count(),
        2,
        "the alias pipe splits no cell"
    );
}

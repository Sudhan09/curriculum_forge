//! The Banned content check, by the repo's G3 and the course's tone lint.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use checks::{CheckFinding, CheckInputs, run_all};
use course::{Course, PackageId};

fn findings(documents: &[(&str, &str)]) -> Vec<CheckFinding> {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01");
    let files: BTreeMap<String, Vec<u8>> = documents
        .iter()
        .map(|(kind, text)| (format!("drafts/{kind}.md"), text.as_bytes().to_vec()))
        .collect();
    run_all(&CheckInputs::for_package(&course, &id, files))
        .into_iter()
        .find(|r| r.check == "banned")
        .expect("a report")
        .findings
}

const CLEAN: &str = "# Theory\n\n### Concept 1 - Sets\n\nA set keeps one copy of each item.\n";

#[test]
fn an_em_dash_is_a_finding() {
    assert_eq!(findings(&[("theory", CLEAN)]), []);
    let dashed = CLEAN.replace("copy of", "copy \u{2014} of");
    let found = findings(&[("theory", &dashed)]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].section, "Concept 1 - Sets");
    assert!(found[0].what.contains("line 5: an em dash"), "{found:?}");
    assert!(
        !found[0].what.contains("em_dash"),
        "reported twice: {found:?}"
    );
    let in_code = format!("{CLEAN}\n```python\nx = 1  # one \u{2014} two\n```\n");
    assert_eq!(findings(&[("theory", &in_code)]), []);
}

#[test]
fn each_kind_of_banned_content_is_a_finding() {
    let text = "# Theory\n\n### Concept 1 - Sets\n\n\
Spend 10 minutes on this.\n\n\
Next: the sorted list.\n\n\
This builds on D12 and S3:A1.2 from before.\n\n\
Ada: what is a set?\n\nBob: a bag without copies.\n\nAda: right.\n\n\
Additionally, sets are fast.\n\n\
### Concept 2 - The Circuit Breaker Pattern\n\nIt opens after failures.\n";
    let found = findings(&[("theory", text)]);
    let all: String = found.iter().map(|f| f.what.clone()).collect();
    for expected in [
        "line 5: time estimate 'Spend 10 minutes'",
        "line 7: meta line 'Next:'",
        "line 9: internal code 'D12'",
        "line 9: internal code 'S3:A1.2'",
        "line 15: dialogue characters (Bob, Ada)",
        "line 17: 'Additionally' (ai_vocabulary: Use a plain word instead.)",
        "line 19: a title-case heading",
    ] {
        assert!(all.contains(expected), "no {expected:?} in {found:?}");
    }
}

#[test]
fn allowed_forms_are_not_findings() {
    let text = "# Theory\n\n### Concept 1 - Sets\n\n\
A set keeps `D12` apart, and **Next:** is a bold label.\n\n\
Groups G1-G6 and A0-A4 are the learner's names.\n\n\
See [[p01_theory#Crucial facts|the facts]] and `additionally` in code.\n\n\
## Round 4 - Mock interview\n\nSpend 10 minutes on each question.\n\n\
## Why this week matters\n\nIt uses Python and Postgres.\n";
    assert_eq!(findings(&[("practical", text)]), []);
}

#[test]
fn a_letter_range_outside_the_learner_names_is_a_finding() {
    let text = "# Theory\n\n### Concept 1 - Sets\n\nCases K1-K4 come next, and D1-D3 too.\n";
    let all: String = findings(&[("theory", text)])
        .iter()
        .map(|f| f.what.clone())
        .collect();
    assert!(all.contains("internal code 'K1-K4'"), "{all}");
    assert!(all.contains("internal code 'D1-D3'"), "{all}");
}

#[test]
fn a_heading_finding_names_its_own_heading() {
    let text = "# Theory\n\n### Concept 1 - Sets\n\nA set.\n\n### Concept 2 - The Circuit Breaker Pattern\n\nIt opens.\n";
    let found = findings(&[("theory", text)]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].section, "Concept 2 - The Circuit Breaker Pattern");
}

#[test]
fn code_closed_by_a_longer_fence_or_left_open_is_not_prose() {
    let closed =
        "# Theory\n\n### Concept 1 - Sets\n\n```python\nx = 1  # a \u{2014} dash\n````\n\nA set.\n";
    assert_eq!(findings(&[("theory", closed)]), []);
    let open =
        "# Theory\n\n### Concept 1 - Sets\n\nA set.\n\n```python\nx = 1  # a \u{2014} dash\n";
    assert_eq!(findings(&[("theory", open)]), []);
}

#[test]
fn tone_words_and_phrases_match_at_their_word_edges() {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let found = |text: &str| {
        let files = BTreeMap::from([("drafts/theory.md".to_string(), text.as_bytes().to_vec())]);
        let mut inputs = CheckInputs::new(&course, files);
        inputs.tone_lint = vec![course::ToneRule {
            id: "filler".to_string(),
            kind: "phrases".to_string(),
            patterns: vec![
                "certainly!".to_string(),
                "of course[,.!]".to_string(),
                "delv(e|es)".to_string(),
            ],
            message: "Say it plainly.".to_string(),
        }];
        run_all(&inputs)
            .into_iter()
            .find(|r| r.check == "banned")
            .expect("a report")
            .findings
    };
    for text in [
        "Certainly! Here it is.",
        "Of course, this works.",
        "We delve into sets.",
    ] {
        let doc = format!("# Theory\n\n### Concept 1 - Sets\n\n{text}\n");
        assert_eq!(found(&doc).len(), 1, "{text}");
    }
    for text in [
        "Uncertainly! it moved.",
        "Of courses there are many.",
        "Delved is past.",
    ] {
        let doc = format!("# Theory\n\n### Concept 1 - Sets\n\n{text}\n");
        assert_eq!(found(&doc), [], "{text}");
    }
}

#[test]
fn an_unclosed_fence_in_a_callout_ends_with_the_callout() {
    let text = "# Theory\n\n### Concept 1 - Sets\n\n> [!note] A note\n> ```python\n> x = 1\n\n\
A set \u{2014} plain prose after the callout.\n";
    let found = findings(&[("theory", text)]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].what.contains("line 9"), "{found:?}");
}

#[test]
fn the_shipped_tone_words_match_every_form() {
    let text = "# Theory\n\n### Concept 1 - Sets\n\nIt delves deep.\n\nAn enhancement helps.\n\nIt utilizes sets.\n";
    let lint = include_str!("../../../tools/forge-tools/data/tone-lint.json");
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    std::fs::write(dir.path().join("design/tone/lint.json"), lint).expect("the shipped lint");
    let course = Course::open(dir.path()).expect("the course loads");
    let files = BTreeMap::from([("drafts/theory.md".to_string(), text.as_bytes().to_vec())]);
    let found = run_all(&CheckInputs::new(&course, files))
        .into_iter()
        .find(|r| r.check == "banned")
        .expect("a report")
        .findings;
    let all: String = found.iter().map(|f| f.what.clone()).collect();
    for word in ["'delves'", "'enhancement'", "'utilizes'"] {
        assert!(all.to_lowercase().contains(word), "{word}: {all}");
    }
}

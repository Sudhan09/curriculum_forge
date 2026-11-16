//! The Words check counts prose only: sentences, Theory concepts, Practical paragraphs and Round 1 openings.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use checks::{CheckFinding, CheckInputs, run_all};
use course::Course;

/// The Words findings for these drafts.
fn words(drafts: &[(&str, String)]) -> Vec<CheckFinding> {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let files: BTreeMap<String, Vec<u8>> = drafts
        .iter()
        .map(|(kind, text)| (format!("drafts/{kind}.md"), text.clone().into_bytes()))
        .collect();
    run_all(&CheckInputs::new(&course, files))
        .into_iter()
        .find(|r| r.check == "words")
        .expect("a words report")
        .findings
}

/// A sentence of n words.
fn sentence(n: usize) -> String {
    let mut words = vec!["word"; n].join(" ");
    words.push('.');
    words
}

/// Sentences totalling n words, each at most 10.
fn prose(n: usize) -> String {
    let mut out = Vec::new();
    let mut left = n;
    while left > 0 {
        let take = left.min(10);
        out.push(sentence(take));
        left -= take;
    }
    out.join(" ")
}

#[test]
fn a_21_word_sentence_is_a_finding() {
    let theory = format!(
        "# Theory\n\n### Concept 1 - Retries\n\n{}\n\n{}\n",
        sentence(20),
        sentence(21)
    );
    let found = words(&[("theory", theory)]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].document, "theory");
    assert_eq!(found[0].section, "Concept 1 - Retries");
    assert!(
        found[0].what.contains("line 7: a sentence of 21 words"),
        "{}",
        found[0].what
    );
}

#[test]
fn a_concept_holds_500_words_and_no_more() {
    let concept = |n: usize| format!("### Concept {n}\n\n{}\n\n", prose(n));
    let theory = format!("# Theory\n\n{}{}", concept(500), concept(501));
    let found = words(&[("theory", theory)]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].section, "Concept 501");
    assert!(found[0].what.contains("the concept has 501 words"));
}

#[test]
fn code_output_tables_lists_headings_and_instructions_never_count() {
    let long = vec!["word"; 30].join(" ");
    let theory = format!(
        "# Theory\n\n### Concept 1 - {long}\n\nShort and plain.\n\n```python\nx = '{long}'\n```\n\n\
         ```text\n{long}\n```\n\n| a | b |\n|---|---|\n| {long} | x |\n\n- {long}\n  {long}\n\n\
         **Step 1 of 2 · `a.py` · {long}**\n\nWrite: {long}\nDone when: {long}\n\n\
         A `{long}` span is no word.\n\n\
         <details><summary>{long}</summary>\n\nThe answer is short.\n\n</details>\n"
    );
    assert_eq!(words(&[("theory", theory)]), []);
}

#[test]
fn a_practical_paragraph_holds_100_words() {
    let practical = format!(
        "# Practical\n\n## Round 2 - Debug round\n\n{}\n\n{}\n",
        prose(100),
        prose(101)
    );
    let found = words(&[("practical", practical)]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].what.contains("a paragraph of 101 words"),
        "{}",
        found[0].what
    );
}

#[test]
fn a_round_one_opening_has_50_to_70_words() {
    let part = |n: usize, words: usize| {
        format!(
            "### Part {n} - Something\n\n{}\n\n```bash\nuv add httpx\n```\n\n---\n\n\
             **Step 1 of 2 · `a.py` · Do it**\n\n{}\n\n",
            prose(words),
            prose(80)
        )
    };
    let practical = format!(
        "# Practical\n\n## Round 1 - Build\n\n{}{}{}## Round 2 - Debug round\n\n### Part 9 - Not round one\n\n{}\n",
        part(1, 60),
        part(2, 49),
        part(3, 71),
        prose(20)
    );
    let found = words(&[("practical", practical)]);
    let sections: Vec<&str> = found.iter().map(|f| f.section.as_str()).collect();
    assert_eq!(
        sections,
        ["Part 2 - Something", "Part 3 - Something"],
        "{found:?}"
    );
    assert!(found[0].what.contains("opening has 49 words"));
    assert!(found[1].what.contains("opening has 71 words"));
}

#[test]
fn a_sentence_ends_after_bold_or_a_quote() {
    let eleven = ["word"; 11].join(" ");
    let theory = format!(
        "# Theory\n\n### Concept 1 - Retries\n\n**{eleven}.** {eleven}. \"{eleven}.\" {eleven}.\n"
    );
    assert_eq!(words(&[("theory", theory)]), []);
}

#[test]
fn a_round_one_part_with_no_prose_has_an_empty_opening() {
    let practical =
        "# Practical\n\n## Round 1 - Build\n\n### Part 1 - Load\n\n```bash\npip install x\n```\n\n\
**Step 1 - Read**\n\nWrite: the loader.\n"
            .to_string();
    let found = words(&[("practical", practical)]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].section, "Part 1 - Load");
    assert!(
        found[0].what.contains("the part's opening has 0 words"),
        "{found:?}"
    );
}

#[test]
fn a_shorter_fence_inside_a_longer_one_is_still_code() {
    let theory = format!(
        "# Theory\n\n### Concept 1 - Sets\n\nA set.\n\n````markdown\n```\n{}\n```\n````\n",
        sentence(30)
    );
    assert_eq!(words(&[("theory", theory)]), []);
}

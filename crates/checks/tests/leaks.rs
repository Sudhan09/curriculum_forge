//! The No answer leaks check, and the Answers check beside it, by the repo's G8 and G9.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use checks::{CheckFinding, CheckInputs, run_all};
use course::Course;

fn findings(check: &str, documents: &[(&str, &str)]) -> Vec<CheckFinding> {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let files: BTreeMap<String, Vec<u8>> = documents
        .iter()
        .map(|(kind, text)| (format!("drafts/{kind}.md"), text.as_bytes().to_vec()))
        .collect();
    run_all(&CheckInputs::new(&course, files))
        .into_iter()
        .find(|r| r.check == check)
        .expect("a report")
        .findings
}

#[test]
fn an_unfolded_answer_is_a_leak() {
    let theory = "# Theory\n\n### Concept 1 - Sets\n\n**Your turn:** dedupe it.\n\n> [!success] Answer\n> Use a set.\n";
    let found = findings("leaks", &[("theory", theory)]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].section, "Concept 1 - Sets");
    assert!(
        found[0]
            .what
            .contains("line 7: an unfolded [!success] shows its answer"),
        "{found:?}"
    );
    let folded = theory.replace("> [!success] Answer", "> [!success]- Answer");
    assert_eq!(findings("leaks", &[("theory", &folded)]), []);
}

const PRACTICAL: &str = "# Practical\n\n## Round 1 - Build\n\n### Part 1 - Load\n\n\
> [!tip]- Hint\n> ```python\n> def load(path: str) -> list[str]:\n>     \"\"\"Read the lines.\"\"\"\n>     ...\n> ```\n\n\
## Round 2 - Debug round\n\nThe worked story:\n\n**Cause:** an example the template shows.\n\n\
### Bug 1 - Lost rows\n\nThe count is short.\n\n| Signal | Cause |\n| --- | --- |\n| short count | |\n";

#[test]
fn a_practical_on_the_template_leaks_nothing() {
    assert_eq!(findings("leaks", &[("practical", PRACTICAL)]), []);
}

#[test]
fn bug_answers_hint_code_and_concept_links_are_leaks() {
    let leaky = PRACTICAL
        .replace(
            ">     ...\n",
            ">     return open(path).read().splitlines()\n",
        )
        .replace(
            "The count is short.\n",
            "The count is short. See [[w01_theory#Sets]].\n\n**Fix:** use a list.\n",
        )
        .replace("| short count | |", "| short count | dedupe drops rows |");
    let found = findings("leaks", &[("practical", &leaky)]);
    let all: String = found
        .iter()
        .map(|f| f.what.clone())
        .collect::<Vec<_>>()
        .join("\n");
    for problem in [
        "a hint shows code beyond a signature: 'return open(path).read().splitlines()'",
        "Bug 1 - Lost rows names its concept outside the folded hint",
        "a bug's Fix is answer content",
        "the table's 'Cause' column is answer content",
    ] {
        assert!(all.contains(problem), "{problem}: {all}");
    }
    assert!(
        !all.contains("a bug's Cause"),
        "the worked story before Bug 1 is exempt: {all}"
    );
}

#[test]
fn answer_code_shown_in_the_practical_is_a_leak() {
    let solution = "```python\ndef dedupe(rows):\n    seen = set()\n    out = []\n    for row in rows:\n        if row not in seen:\n            out.append(row)\n    return out\n```\n";
    let practical =
        format!("# Practical\n\n## Round 1 - Build\n\n### Part 1 - Dedupe\n\n{solution}");
    let answers = format!("# Answers\n\n## Part reference notes\n\n{solution}");
    let found = findings("leaks", &[("practical", &practical), ("answers", &answers)]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].document, "practical");
    assert!(
        found[0]
            .what
            .contains("answer code from the answer file's line 5"),
        "{found:?}"
    );
}

#[test]
fn an_exercise_without_a_folded_answer_is_a_finding() {
    let theory = "# Theory\n\n### Concept 1 - Sets\n\n**Your turn:** dedupe it.\n\n**Check:** what is len(set())?\n\n\
<details><summary>Answer</summary>\n\n0\n\n</details>\n";
    let found = findings("answers", &[("theory", theory)]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0]
            .what
            .contains("line 5: '**Your turn:** dedupe it.' has no folded answer"),
        "{found:?}"
    );
    assert!(!found[0].what.contains("Check:**"), "{found:?}");
}

#[test]
fn every_bug_needs_its_debrief_with_every_beat_in_order() {
    let practical = "# Practical\n\n## Round 2 - Debug round\n\n**G1 - Empty input** breaks it.\n\n\
### Bug 1 - Lost rows\n\nShort.\n\n### Bug 2 - Wrong order\n\nOdd.\n";
    let beats = "**Signal:** a\n**Guess:** b\n**Check:** c\n**Cause:** d\n**Fix:** e\n**Guard:** f\n**Next:** g\n";
    let swapped = beats.replace("**Cause:** d\n**Fix:** e", "**Fix:** e\n**Cause:** d");
    let answers =
        format!("# Answers\n\n## Bug debriefs\n\n### Bug 1\n\n{beats}\n### Bug 2\n\n{swapped}");
    let found = findings(
        "answers",
        &[("practical", practical), ("answers", &answers)],
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].document, "answers");
    assert!(
        found[0]
            .what
            .contains("Bug 2's debrief beats are out of order"),
        "{found:?}"
    );
    assert!(found[0].what.contains("G1 has no debrief"), "{found:?}");
    assert!(!found[0].what.contains("Bug 1"), "{found:?}");
}

#[test]
fn a_signature_over_several_lines_is_not_a_leak() {
    let spread = PRACTICAL.replace(
        "> def load(path: str) -> list[str]:\n",
        "> def load(\n>     path: str,\n>     *,\n>     **options: str,\n> ) -> list[str]:\n",
    );
    assert_eq!(findings("leaks", &[("practical", &spread)]), []);
    let leaky = spread.replace(">     ...\n", ">     return []\n");
    let found = findings("leaks", &[("practical", &leaky)]);
    assert!(
        found.iter().any(|f| f
            .what
            .contains("a hint shows code beyond a signature: 'return []'")),
        "{found:?}"
    );
}

#[test]
fn a_whole_short_answer_shown_in_the_practical_is_a_leak() {
    let solution = "```python\ndef dedupe(rows):\n    return sorted(set(rows))\n```\n";
    let practical =
        format!("# Practical\n\n## Round 1 - Build\n\n### Part 1 - Dedupe\n\n{solution}");
    let answers = format!("# Answers\n\n## Part reference notes\n\n{solution}");
    let found = findings("leaks", &[("practical", &practical), ("answers", &answers)]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0]
            .what
            .contains("answer code from the answer file's line 5"),
        "{found:?}"
    );
    let skeleton = practical.replace("    return sorted(set(rows))\n", "    ...\n");
    assert_eq!(
        findings("leaks", &[("practical", &skeleton), ("answers", &answers)]),
        []
    );
}

#[test]
fn code_after_a_signatures_colon_in_a_hint_is_a_leak() {
    for (from, to) in [
        (
            "> def load(path: str) -> list[str]:\n",
            "> def load(path: str) -> list[str]: return []\n",
        ),
        (
            "> def load(path: str) -> list[str]:\n",
            "> def load(\n>     path: str,\n> ) -> list[str]: return []\n",
        ),
    ] {
        let leaky = PRACTICAL.replace(from, to);
        let found = findings("leaks", &[("practical", &leaky)]);
        assert!(
            found
                .iter()
                .any(|f| f.what.contains("a hint shows code beyond a signature")),
            "{to}: {found:?}"
        );
    }
}

#[test]
fn a_concept_link_quoted_outside_the_folded_hint_is_a_leak() {
    let quoted = PRACTICAL.replace(
        "The count is short.\n",
        "The count is short.\n\n> See [[w01_theory#Sets]].\n",
    );
    let found = findings("leaks", &[("practical", &quoted)]);
    assert!(
        found
            .iter()
            .any(|f| f.what.contains("names its concept outside the folded hint")),
        "{found:?}"
    );
    let hinted = PRACTICAL.replace(
        "The count is short.\n",
        "The count is short.\n\n> [!tip]- Hint\n> See [[w01_theory#Sets]].\n",
    );
    assert_eq!(findings("leaks", &[("practical", &hinted)]), []);
}

#[test]
fn a_hint_whose_body_is_only_a_docstring_is_not_a_leak() {
    let inline = PRACTICAL.replace(
        "> def load(path: str) -> list[str]:\n>     \"\"\"Read the lines.\"\"\"\n>     ...\n",
        "> def load(path: str) -> list[str]: \"\"\"Read the lines.\"\"\"\n",
    );
    assert_ne!(inline, PRACTICAL);
    assert_eq!(findings("leaks", &[("practical", &inline)]), []);
}

#[test]
fn a_one_line_answer_shown_whole_is_a_leak() {
    let solution = "```python\ndef dedupe(rows): return sorted(set(rows))\n```\n";
    let practical =
        format!("# Practical\n\n## Round 1 - Build\n\n### Part 1 - Dedupe\n\n{solution}");
    let answers = format!("# Answers\n\n## Part reference notes\n\n{solution}");
    let found = findings("leaks", &[("practical", &practical), ("answers", &answers)]);
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn a_hint_left_open_at_the_end_is_read_to_its_last_line() {
    let practical = "# Practical\n\n## Round 1 - Build\n\n### Part 1 - Load\n\n\
> [!tip]- Hint\n> ```python\n> def load(path: str) -> list[str]:\n>     return []";
    let found = findings("leaks", &[("practical", practical)]);
    assert!(
        found.iter().any(|f| f
            .what
            .contains("a hint shows code beyond a signature: 'return []'")),
        "{found:?}"
    );
}

#[test]
fn a_one_line_body_is_read_statement_by_statement() {
    for (body, leaks) in [
        ("\"\"\"Read the lines.\"\"\"  # a skeleton", false),
        ("\"\"\"Read the lines.\"\"\"; return \"x\"", true),
        ("\"Read \\\"the\\\" lines.\"", false),
        ("return \"a # not a comment\"", true),
        ("...  # fill this in", false),
    ] {
        let hint = PRACTICAL.replace(
            "> def load(path: str) -> list[str]:\n>     \"\"\"Read the lines.\"\"\"\n>     ...\n",
            &format!("> def load(path: str) -> list[str]: {body}\n"),
        );
        assert_ne!(hint, PRACTICAL);
        let found = findings("leaks", &[("practical", &hint)]);
        assert_eq!(
            found
                .iter()
                .any(|f| f.what.contains("a hint shows code beyond a signature")),
            leaks,
            "{body}: {found:?}"
        );
    }
}

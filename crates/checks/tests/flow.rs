//! The Build flow check: each Round 1 part on the approved Practical template's layout, by the repo's G11.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use checks::{CheckFinding, CheckInputs, run_all};
use course::{Course, PackageId};

/// The Build flow findings on a Practical, with the plan's first `topics` days made topic days.
fn findings(practical: &str, topics: usize) -> Vec<CheckFinding> {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01");
    let mut plan = course.week_plan(&id).expect("P01's plan").clone();
    for day in plan.days.iter_mut().take(topics) {
        day.shape = Some("content".to_string());
    }
    let files = BTreeMap::from([(
        "drafts/practical.md".to_string(),
        practical.as_bytes().to_vec(),
    )]);
    run_all(&CheckInputs::new(&course, files).with_plan(Some(&plan)))
        .into_iter()
        .find(|r| r.check == "flow")
        .expect("a report")
        .findings
}

const PART: &str = "# Week 1 Practical - Lines, tests\n\n## Round 1 - Build\n\n### Part 1 - Load the lines\n\n\
The log has 1,204 lines, and the old loader dropped the last one.\n\n```bash\nuv add pytest\n```\n\n---\n\n\
**Step 1 of 2 · `load.py` · Read the file**\n\nRead each line.\n\nWrite: `load(path)`.\nDone when: it returns the lines.\n\n\
<details><summary>Answer</summary>\n\n```python\ndef load(path):\n    return open(path).read().splitlines()\n```\n\n</details>\n\n---\n\n\
**Step 2 of 2 · `test_load.py` · Test the loader**\n\nTest it on two lines.\n\nWrite: one test.\nDone when: it passes.\n\n\
<details><summary>Answer</summary>\n\n```python\nfrom load import load\n\n\ndef test_load(tmp_path):\n    \
(tmp_path / \"a.txt\").write_text(\"x\\ny\\n\")\n    assert load(tmp_path / \"a.txt\") == [\"x\", \"y\"]\n```\n\n</details>\n\n\
| Input | Output |\n| --- | --- |\n| two lines | `['x', 'y']` |\n\n\
**Reuse it** · the loader's shape:\n\n```text\ndef load(path): return <lines>\n```\n\n\
**Your turn** · what does an empty file give?\n\n<details><summary>Answer</summary>\n\nAn empty list.\n\n</details>\n\n\
### Put it together\n\nRun the tool end to end.\n\n## Round 2 - Debug round\n";

fn all(found: &[CheckFinding]) -> String {
    found.iter().map(|f| f.what.clone()).collect()
}

#[test]
fn a_part_on_the_template_is_not_a_finding() {
    assert_eq!(findings(PART, 1), []);
}

#[test]
fn a_part_without_reuse_it_is_a_finding() {
    let cut = PART.replace(
        "**Reuse it** · the loader's shape:\n\n```text\ndef load(path): return <lines>\n```\n\n",
        "",
    );
    let found = findings(&cut, 1);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].section, "Part 1 - Load the lines");
    assert!(
        found[0]
            .what
            .contains("it doesn't end with 'Reuse it' and then 'Your turn'"),
        "{found:?}"
    );
}

#[test]
fn steps_tests_setup_and_placeholders_are_judged() {
    let broken = PART
        .replace("Done when: it passes.\n", "")
        .replace("```bash\nuv add pytest\n```\n\n", "")
        .replace("| two lines | `['x', 'y']` |", "| two lines | … |")
        .replace(
            "**Reuse it**",
            "```python\ndef test_a():\n    pass\n\n\ndef test_b():\n    pass\n\n\ndef test_c():\n    pass\n```\n\n**Reuse it**",
        );
    let found = all(&findings(&broken, 1));
    for expected in [
        "no setup commands before Step 1",
        "step 2 lacks 'Write:', 'Done when:' and a folded answer, in that order",
        "4 tests, more than 3",
        "a test outside a folded answer",
        "a placeholder in place of a real value",
    ] {
        assert!(found.contains(expected), "no {expected:?} in {found}");
    }
}

#[test]
fn step_count_order_and_part_count_are_judged() {
    let one = PART.replace("Step 1 of 2", "Step 1 of 1");
    let found = all(&findings(&one, 1));
    assert!(found.contains("step 1 of 1 is out of order"), "{found}");
    let lone = PART.replace(
        "**Step 2 of 2 · `test_load.py` · Test the loader**",
        "Then test it.",
    );
    let found = all(&findings(&lone, 1));
    assert!(found.contains("1 labelled steps, not 2 to 4"), "{found}");
    let found = all(&findings(PART, 2));
    assert!(
        found.contains("Round 1 has 1 parts, not one per topic (2)"),
        "{found}"
    );
}

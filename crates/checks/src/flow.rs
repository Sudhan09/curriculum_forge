//! The Build flow check: each Round 1 part on the approved Practical template's layout, by the repo's G11.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;

use crate::prose::Doc;
use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "flow",
    rule: "Round 1 has one part per topic. Each part has no heading inside it, setup commands before Step 1, and 2 to 4 \
           labelled steps in order, each with Write, Done when and its folded answer in that order; it ends with Reuse \
           it, holding a template block, then Your turn; it has at most 3 tests, each inside a folded answer; and no \
           table row in Round 1 holds a placeholder for a real value.",
    source: include_str!("flow.rs"),
    rule_data,
    run,
};

const ROUND: &str = "Round 1 - Build";
const PART: &str = r"^Part \d+ - ";
const STEP: &str = r"^\*\*Step (\d+) of (\d+) · `[^`]+` · .+\*\*$";
/// The line that opens a folded answer on the study_master templates.
const ANSWER: &str = "<details><summary>Answer</summary>";
const SHELL: [&str; 4] = ["bash", "sh", "shell", "console"];
const REUSE: &str = "**Reuse it** ·";
const TURN: &str = "**Your turn** ·";
/// A placeholder in place of a value; `...` counts only outside code spans and away from other dots and words.
const PLACEHOLDER: &str = r"…|\betc\.|\bsome value\b";
/// The plan's day shapes that each bring one topic, so one part.
const TOPIC_SHAPES: [&str; 2] = ["content", "spine"];

static PATTERNS: LazyLock<Option<(Regex, Regex, Regex, Regex)>> = LazyLock::new(|| {
    Some((
        Regex::new(PART).ok()?,
        Regex::new(STEP).ok()?,
        Regex::new(PLACEHOLDER).ok()?,
        Regex::new(r"\.\.\.").ok()?,
    ))
});

/// How many topics the week's plan gives Round 1; none when the plan names no topic day.
fn topics(inputs: &CheckInputs) -> usize {
    inputs.plan.as_ref().map_or(0, |plan| {
        plan.days
            .iter()
            .filter(|d| {
                d.shape
                    .as_deref()
                    .is_some_and(|s| TOPIC_SHAPES.contains(&s))
            })
            .count()
    })
}

fn rule_data(inputs: &CheckInputs) -> String {
    format!(
        "{ROUND} {PART} {STEP} {ANSWER} {SHELL:?} {REUSE} {TURN} {PLACEHOLDER} {TOPIC_SHAPES:?} {}",
        topics(inputs)
    )
}

/// Whether a table row shows a placeholder for a value: "…", "etc.", "some value", or "..." outside code spans.
fn placeholder(row: &str, words: &Regex, dots: &Regex) -> bool {
    if words.is_match(row) {
        return true;
    }
    let prose: String = row.split('`').step_by(2).collect::<Vec<_>>().join(" ");
    dots.find_iter(&prose).any(|m| {
        let before = prose[..m.start()].chars().next_back();
        let after = prose[m.end()..].chars().next();
        let free = |c: Option<char>| c.is_none_or(|c| c != '.' && !c.is_alphanumeric() && c != '_');
        free(before) && free(after)
    })
}

/// Whether a line sits in a hardware callout, whose values may stand for a machine's own.
fn in_hardware(doc: &Doc<'_>, line: usize) -> bool {
    for j in (0..=line).rev() {
        let depth = crate::prose::quote_depth(doc.lines[j]);
        if doc.lines[j].contains("[!hardware]") {
            return depth > 0
                && (j..=line).all(|k| crate::prose::quote_depth(doc.lines[k]) >= depth);
        }
        if depth == 0 {
            return false;
        }
    }
    false
}

/// One part's problems against the template's Round 1 rules.
fn part_problems(doc: &Doc<'_>, step: &Regex, first: usize, end: usize) -> Vec<String> {
    let mut problems = Vec::new();
    let text: Vec<(usize, &str)> = (first + 1..end)
        .filter(|n| !doc.in_code(*n))
        .map(|n| (n, doc.lines[n].trim()))
        .filter(|(_, line)| !line.is_empty())
        .collect();
    if let Some((_, _, inner)) = doc
        .heads
        .iter()
        .find(|(at, level, _)| (first + 1..end).contains(at) && *level > 3)
    {
        problems.push(format!("a heading inside it ('{inner}')"));
    }
    let steps: Vec<(usize, u32, u32)> = text
        .iter()
        .filter_map(|(n, line)| {
            let caps = step.captures(line)?;
            let number = |k| caps.get(k).and_then(|m| m.as_str().parse().ok());
            Some((*n, number(1)?, number(2)?))
        })
        .collect();
    if !(2..=4).contains(&steps.len()) {
        problems.push(format!("{} labelled steps, not 2 to 4", steps.len()));
        return problems;
    }
    let count = u32::try_from(steps.len()).unwrap_or(u32::MAX);
    for (k, (_, n, of)) in (1..).zip(&steps) {
        if (*n, *of) != (k, count) {
            problems.push(format!("step {n} of {of} is out of order"));
        }
    }
    let first_step = steps[0].0;
    let setup = doc
        .blocks
        .iter()
        .any(|b| first < b.start && b.start < first_step && SHELL.contains(&b.info));
    if !setup {
        problems.push("no setup commands before Step 1".to_string());
    }
    let find = |lead: &str| {
        text.iter()
            .find(|(_, line)| line.starts_with(lead))
            .map(|(n, _)| *n)
    };
    let (Some(reuse), Some(turn)) = (find(REUSE), find(TURN)) else {
        problems.push("it doesn't end with 'Reuse it' and then 'Your turn'".to_string());
        return problems;
    };
    if reuse > turn {
        problems.push("it doesn't end with 'Reuse it' and then 'Your turn'".to_string());
        return problems;
    }
    if !doc
        .blocks
        .iter()
        .any(|b| reuse < b.start && b.start < turn && b.info == "text")
    {
        problems.push("'Reuse it' has no template block".to_string());
    }
    for (k, (at, n, _)) in steps.iter().enumerate() {
        let stop = steps.get(k + 1).map_or(reuse, |s| s.0);
        let lead = |lead: &str| {
            text.iter()
                .find(|(i, line)| *at < *i && *i < stop && line.starts_with(lead))
                .map(|(i, _)| *i)
        };
        let order = [lead("Write:"), lead("Done when:"), lead(ANSWER)];
        let in_order = match order {
            [Some(write), Some(done), Some(answer)] => write < done && done < answer,
            _ => false,
        };
        if !in_order {
            problems.push(format!(
                "step {n} lacks 'Write:', 'Done when:' and a folded answer, in that order"
            ));
        }
    }
    let spans: Vec<(usize, usize)> = text
        .iter()
        .filter(|(_, line)| *line == ANSWER)
        .map(|(open, _)| {
            let close = text
                .iter()
                .find(|(i, line)| i > open && *line == "</details>")
                .map_or(*open, |(i, _)| *i);
            (*open, close)
        })
        .collect();
    let tests: Vec<(usize, usize)> = doc
        .blocks
        .iter()
        .filter(|b| first < b.start && b.start < end)
        .map(|b| {
            let count = (b.start + 1..b.end)
                .filter(|n| doc.lines[*n].contains("def test_"))
                .count();
            (b.start, count)
        })
        .filter(|(_, count)| *count > 0)
        .collect();
    let total: usize = tests.iter().map(|(_, count)| count).sum();
    if total > 3 {
        problems.push(format!("{total} tests, more than 3"));
    }
    for (start, _) in tests {
        if !spans
            .iter()
            .any(|(open, close)| *open < start && start < *close)
        {
            problems.push(format!(
                "line {}: a test outside a folded answer",
                start + 1
            ));
        }
    }
    problems
}

fn run(inputs: &CheckInputs) -> Vec<CheckFinding> {
    let (Some((part, step, words, dots)), Some(text)) =
        (PATTERNS.as_ref(), inputs.document("practical"))
    else {
        return Vec::new();
    };
    let doc = Doc::read(&text);
    let Some((_, round_start, round_end)) =
        doc.sections(2).into_iter().find(|(t, _, _)| *t == ROUND)
    else {
        return Vec::new();
    };
    let mut problems: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let parts: Vec<(&str, usize, usize)> = doc
        .sections(3)
        .into_iter()
        .filter(|(title, at, _)| round_start < *at && *at < round_end && part.is_match(title))
        .collect();
    let want = topics(inputs);
    if want > 0 && parts.len() != want {
        problems.entry(ROUND.to_string()).or_default().push(format!(
            "Round 1 has {} parts, not one per topic ({want})",
            parts.len()
        ));
    }
    for (title, first, end) in &parts {
        let found = part_problems(&doc, step, *first, (*end).min(round_end));
        if !found.is_empty() {
            problems
                .entry((*title).to_string())
                .or_default()
                .extend(found);
        }
    }
    for n in round_start..round_end {
        let line =
            crate::prose::unquote(doc.lines[n], crate::prose::quote_depth(doc.lines[n])).trim();
        if line.starts_with('|')
            && !doc.in_code(n)
            && !in_hardware(&doc, n)
            && placeholder(line, words, dots)
        {
            let short: String = line.chars().take(60).collect();
            problems.entry(doc.section_of(n)).or_default().push(format!(
                "line {}: a placeholder in place of a real value: '{short}'",
                n + 1
            ));
        }
    }
    problems
        .into_iter()
        .map(|(section, list)| CheckFinding {
            document: "practical".to_string(),
            section,
            what: format!("Build flow: {}", list.join("; ")),
            fix: "Lay out each listed Round 1 part as the template does: setup commands, 2 to 4 labelled steps each \
                  with Write, Done when and a folded answer, at most 3 tests inside answers, then Reuse it with its \
                  template and Your turn; and show real values in every table"
                .to_string(),
        })
        .collect()
}

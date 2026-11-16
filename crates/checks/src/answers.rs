//! The Answers check: every Your turn and Check has its folded answer, and every bug its debrief, by the repo's G8.

use std::collections::BTreeMap;

use crate::prose::Doc;
use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "answers",
    rule: "Every Your turn and Check in the Theory and the Practical has a folded answer before the next heading or \
           exercise, and every Practical bug and gauntlet item has its debrief in the answer file, with Signal, \
           Guess, Check, Cause, Fix, Guard and Next in that order.",
    source: include_str!("answers.rs"),
    rule_data,
    run,
};

/// The line that opens a folded answer on the study_master templates.
const ANSWER: &str = "<details><summary>Answer</summary>";
/// A debrief's beats, in order.
const BEATS: [&str; 7] = ["Signal", "Guess", "Check", "Cause", "Fix", "Guard", "Next"];

fn rule_data(_inputs: &CheckInputs) -> String {
    format!("{ANSWER} {BEATS:?}")
}

/// Whether a line asks the learner for an answer.
fn is_exercise(line: &str) -> bool {
    line.starts_with("**Your turn:**")
        || line.starts_with("**Check:**")
        || line.starts_with("**Your turn** ·")
}

/// Whether a line opens a folded answer.
fn opens_answer(line: &str) -> bool {
    line.starts_with("> [!success]-") || line.trim() == ANSWER
}

/// Each exercise without a folded answer before the next heading or exercise.
fn unanswered(doc: &Doc<'_>) -> Vec<(usize, String)> {
    let marks: Vec<usize> = (0..doc.lines.len())
        .filter(|n| !doc.in_code(*n) && is_exercise(doc.lines[*n]))
        .collect();
    let mut found = Vec::new();
    for (k, &at) in marks.iter().enumerate() {
        let next_head = doc.heads.iter().map(|h| h.0).find(|h| *h > at);
        let stop = [next_head, marks.get(k + 1).copied()]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(doc.lines.len());
        if !(at + 1..stop).any(|n| opens_answer(doc.lines[n])) {
            let start: String = doc.lines[at].chars().take(40).collect();
            found.push((
                at,
                format!("line {}: '{start}' has no folded answer", at + 1),
            ));
        }
    }
    found
}

/// The Practical's bugs and gauntlet items that each need a debrief.
fn needs_debrief(practical: &Doc<'_>) -> Vec<String> {
    let mut needs: Vec<String> = practical
        .heads
        .iter()
        .filter(|(_, level, _)| *level == 3)
        .filter_map(|(_, _, title)| {
            let (name, rest) = title.split_once(" - ")?;
            let number = name.strip_prefix("Bug ")?;
            (!rest.is_empty() && !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()))
                .then(|| name.to_string())
        })
        .collect();
    if let Some((_, first, end)) = practical
        .sections(2)
        .into_iter()
        .find(|(title, _, _)| *title == "Round 2 - Debug round")
    {
        for line in &practical.lines[first..end] {
            let Some(rest) = line.strip_prefix("**G") else {
                continue;
            };
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            if !digits.is_empty() && rest[digits.len()..].starts_with(" - ") {
                needs.push(format!("G{digits}"));
            }
        }
    }
    needs
}

/// What is wrong with one debrief's beats.
fn beat_problem(name: &str, text: &str) -> Option<String> {
    let at: Vec<Option<usize>> = BEATS
        .iter()
        .map(|b| text.find(&format!("**{b}:**")))
        .collect();
    let missing: Vec<&str> = BEATS
        .iter()
        .zip(&at)
        .filter(|(_, a)| a.is_none())
        .map(|(b, _)| *b)
        .collect();
    if !missing.is_empty() {
        return Some(format!("{name}'s debrief has no {}", missing.join(", ")));
    }
    let found: Vec<usize> = at.into_iter().flatten().collect();
    found
        .windows(2)
        .any(|pair| pair[1] < pair[0])
        .then(|| format!("{name}'s debrief beats are out of order"))
}

fn run(inputs: &CheckInputs) -> Vec<CheckFinding> {
    let mut problems: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    let texts: BTreeMap<&str, String> = ["theory", "practical", "answers"]
        .into_iter()
        .filter_map(|kind| inputs.document(kind).map(|t| (kind, t)))
        .collect();
    for kind in ["theory", "practical"] {
        let Some(text) = texts.get(kind) else {
            continue;
        };
        let doc = Doc::read(text);
        for (at, problem) in unanswered(&doc) {
            problems
                .entry((kind.to_string(), doc.section_of(at)))
                .or_default()
                .push(problem);
        }
    }
    if let (Some(practical), Some(answers)) = (texts.get("practical"), texts.get("answers")) {
        let answers = Doc::read(answers);
        let debriefs: Vec<(&str, String)> = answers
            .sections(3)
            .into_iter()
            .map(|(title, first, end)| (title, answers.lines[first..end].join("\n")))
            .collect();
        for name in needs_debrief(&Doc::read(practical)) {
            let debrief = debriefs.iter().find(|(title, _)| {
                title
                    .strip_prefix(name.as_str())
                    .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()))
            });
            let problem = match debrief {
                Some((_, text)) => beat_problem(&name, text),
                None => Some(format!("{name} has no debrief")),
            };
            if let Some(problem) = problem {
                problems
                    .entry(("answers".to_string(), String::new()))
                    .or_default()
                    .push(problem);
            }
        }
    }
    problems
        .into_iter()
        .map(|((document, section), list)| CheckFinding {
            document,
            section,
            what: format!("Answers: {}", list.join("; ")),
            fix: "Give each exercise its folded answer, and each bug its debrief with every beat in order".to_string(),
        })
        .collect()
}

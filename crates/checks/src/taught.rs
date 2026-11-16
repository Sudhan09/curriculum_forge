//! The Taught before used check: no term a later week first teaches appears in this package, by the repo's G7.

use std::collections::BTreeMap;

use crate::prose::Doc;
use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "taught",
    rule: "Every term is taught in this package or an earlier one, by the topic index: a term a later week first \
           teaches appears nowhere, except in the Theory's Before you start section, or in the Practical or the \
           Answers when this week's Theory shows it. A plain lower-case word counts only in code.",
    source: include_str!("taught.rs"),
    rule_data,
    run,
};

/// The Theory section that may name what comes later.
const BEFORE_YOU_START: &str = "Before you start";

fn rule_data(inputs: &CheckInputs) -> String {
    let terms: Vec<(&str, &str)> = inputs
        .later_terms
        .iter()
        .map(|t| (t.term.as_str(), t.week.as_str()))
        .collect();
    format!("{BEFORE_YOU_START} {terms:?}")
}

/// Whether the term appears in text as a whole name: no letter, digit, `_` or `-` right before or after it.
fn names(text: &str, term: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    text.match_indices(term).any(|(at, _)| {
        !text[..at].chars().next_back().is_some_and(part)
            && !text[at + term.len()..].chars().next().is_some_and(part)
    })
}

/// A document's text a check reads, without the Theory's Before you start section, and its code alone.
fn texts(doc: &Doc<'_>, skip_before_you_start: bool) -> (String, String) {
    let skip = skip_before_you_start
        .then(|| {
            doc.heads
                .iter()
                .find(|(_, _, title)| *title == BEFORE_YOU_START)
                .map(|(at, level, _)| {
                    let end = doc
                        .heads
                        .iter()
                        .find(|(next, l, _)| next > at && l <= level)
                        .map_or(doc.lines.len(), |h| h.0);
                    *at..end
                })
        })
        .flatten();
    let kept = |n: &usize| skip.as_ref().is_none_or(|range| !range.contains(n));
    let all: Vec<&str> = (0..doc.lines.len())
        .filter(kept)
        .map(|n| doc.lines[n])
        .collect();
    let mut code: Vec<String> = (0..doc.lines.len())
        .filter(|n| kept(n) && doc.in_code(*n))
        .map(|n| doc.lines[n].to_string())
        .collect();
    for line in &all {
        code.extend(line.split('`').skip(1).step_by(2).map(str::to_string));
    }
    (all.join("\n"), code.join("\n"))
}

fn run(inputs: &CheckInputs) -> Vec<CheckFinding> {
    let documents: BTreeMap<&str, String> = ["theory", "practical", "answers"]
        .into_iter()
        .filter_map(|kind| inputs.document(kind).map(|text| (kind, text)))
        .collect();
    let theory = documents.get("theory").cloned().unwrap_or_default();
    let mut findings = Vec::new();
    for (kind, text) in &documents {
        let doc = Doc::read(text);
        let (all, code) = texts(&doc, *kind == "theory");
        let used: Vec<String> = inputs
            .later_terms
            .iter()
            .filter(|t| {
                let plain = t.term.chars().all(|c| c.is_ascii_lowercase());
                names(if plain { &code } else { &all }, &t.term)
            })
            .filter(|t| *kind == "theory" || !names(&theory, &t.term))
            .map(|t| format!("'{}' (taught {})", t.term, t.week))
            .collect();
        if !used.is_empty() {
            findings.push(CheckFinding {
                document: (*kind).to_string(),
                section: String::new(),
                what: format!("Taught before used: {}", used.join(", ")),
                fix: "Leave out what a later week teaches, or teach it in this week's Theory first"
                    .to_string(),
            });
        }
    }
    findings
}

//! The Words check: sentence, concept, paragraph and Round 1 opening limits, counted over prose only.

use std::collections::BTreeMap;

use crate::prose::{self, Doc, Paragraph};
use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "words",
    rule: "A sentence has at most 20 words; a Theory concept at most 500, with no minimum; a Practical paragraph at most \
           100; a Round 1 part's opening 50 to 70. Code, output, tables, diagrams, headings, bullet items and short \
           instructions don't count.",
    source: include_str!("words.rs"),
    rule_data,
    run,
};

const SENTENCE: usize = 20;
const CONCEPT: usize = 500;
const PARAGRAPH: usize = 100;
const OPENING: std::ops::RangeInclusive<usize> = 50..=70;

fn rule_data(_inputs: &CheckInputs) -> String {
    format!("{SENTENCE} {CONCEPT} {PARAGRAPH} {OPENING:?}")
}

/// A Round 1 part: a Part heading under a Round 1 heading of the Practical.
fn round_one_part(p: &Paragraph) -> bool {
    p.h2.starts_with("Round 1") && p.h3.starts_with("Part")
}

/// Every Round 1 part heading's title, read as paragraphs read headings.
fn round_one_parts(text: &str) -> Vec<String> {
    let mut h2 = "";
    let mut parts = Vec::new();
    for (_, level, title) in Doc::read(text).heads {
        match level {
            1 | 2 => h2 = title,
            _ if h2.starts_with("Round 1") && title.starts_with("Part") => {
                parts.push(title.to_string());
            }
            _ => {}
        }
    }
    parts
}

fn run(inputs: &CheckInputs) -> Vec<CheckFinding> {
    let mut findings = Vec::new();
    for kind in ["theory", "practical", "answers"] {
        let Some(text) = inputs.document(kind) else {
            continue;
        };
        let paragraphs = prose::paragraphs(&text);
        let mut problems: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut note = |p: &Paragraph, problem: String| {
            problems
                .entry(p.section().to_string())
                .or_default()
                .push(problem);
        };
        for p in &paragraphs {
            for sentence in prose::sentences(&p.text) {
                let count = prose::words(sentence);
                if count > SENTENCE {
                    note(p, format!("line {}: a sentence of {count} words", p.line));
                }
            }
            let count = prose::words(&p.text);
            if kind == "practical" && count > PARAGRAPH {
                note(p, format!("line {}: a paragraph of {count} words", p.line));
            }
        }
        let mut sections: BTreeMap<&str, (usize, usize, &Paragraph)> = BTreeMap::new();
        for p in &paragraphs {
            let entry = sections.entry(p.section()).or_insert((0, 0, p));
            entry.0 += prose::words(&p.text);
            if p.opening {
                entry.1 += prose::words(&p.text);
            }
        }
        for (total, opening, first) in sections.values() {
            if kind == "theory" && !first.h3.is_empty() && *total > CONCEPT {
                note(first, format!("the concept has {total} words"));
            }
            if kind == "practical" && round_one_part(first) && !OPENING.contains(opening) {
                note(first, format!("the part's opening has {opening} words"));
            }
        }
        if kind == "practical" {
            for part in round_one_parts(&text) {
                if !sections.contains_key(part.as_str()) {
                    problems
                        .entry(part)
                        .or_default()
                        .push("the part's opening has 0 words".to_string());
                }
            }
        }
        for (section, list) in problems {
            findings.push(CheckFinding {
                document: kind.to_string(),
                section,
                what: format!("Words: {}", list.join("; ")),
                fix: format!(
                    "Say less: a sentence at most {SENTENCE} words, a Theory concept at most {CONCEPT}, a Practical \
                     paragraph at most {PARAGRAPH}, a Round 1 opening 50 to 70. Never chop a sentence into fragments."
                ),
            });
        }
    }
    findings
}

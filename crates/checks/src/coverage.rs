//! The Plan coverage check: every concept, bug, defense question, measured number and checkpoint item has a home.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use course::WeekPlan;
use regex::Regex;
use serde_json::Value;

use crate::prose::Doc;
use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "coverage",
    rule: "Every concept, bug, defense question, measured number and checkpoint item in the week plan has a home: a \
           section of its document that shares a quarter of its words, or for a defense question a line of the \
           Practical that shares 40%.",
    source: include_str!("coverage.rs"),
    rule_data,
    run,
};

/// The share of an item's words a section must hold, and a line for a defense question (the repo's G6).
const SECTION_SHARE: f64 = 0.25;
const LINE_SHARE: f64 = 0.4;

/// Words too common to tie an item to its home; words under three letters are dropped anyway.
const COMMON: &[&str] = &[
    "the", "and", "for", "with", "that", "this", "from", "into", "when", "what", "why", "how",
    "does", "your", "you", "are", "was", "were", "will", "can", "must", "its", "not", "but", "all",
    "any", "each", "one", "two", "than", "then", "them", "they", "their", "there", "here", "have",
    "has", "had", "which", "who", "whose", "about", "after", "before", "over", "under", "more",
    "most", "less", "only", "also", "just", "very", "much", "many", "such", "same", "other",
    "another", "every", "some", "out", "off", "use", "used", "uses", "using", "make", "makes",
    "made", "way", "ways", "like",
];

static SPAN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"`([^`]+)`").ok());
static NAME: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"[A-Za-z_][A-Za-z0-9_]*").ok());
static WORD: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"[A-Za-z][A-Za-z0-9_]*|\d+(?:\.\d+)?").ok());
static TIMEBOX: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"[≤<]\s*\d+\s*(?:s|sec|seconds|min|minutes)\b").ok());

/// The words that tie text to a plan item: names inside code spans, and other words without common ones or plurals.
fn tokens(text: &str) -> BTreeSet<String> {
    let (Some(span), Some(name), Some(word)) = (SPAN.as_ref(), NAME.as_ref(), WORD.as_ref()) else {
        return BTreeSet::new();
    };
    let mut found = BTreeSet::new();
    for code in span.captures_iter(text) {
        found.extend(
            name.find_iter(&code[1])
                .map(|m| m.as_str().to_lowercase())
                .filter(|w| w.len() > 1),
        );
    }
    let prose = span.replace_all(text, " ");
    for w in word.find_iter(&prose) {
        let w = w.as_str().to_lowercase();
        let digits = w.chars().all(|c| c.is_ascii_digit() || c == '.');
        if COMMON.contains(&w.as_str()) || (w.len() < 3 && !digits) {
            continue;
        }
        let plural = w.len() > 4 && w.ends_with('s') && !w.ends_with("ss");
        found.insert(if plural {
            w[..w.len() - 1].to_string()
        } else {
            w
        });
    }
    found
}

/// The text of a plan field, as {"text": ...}.
fn text_of(value: &Value) -> &str {
    value["text"].as_str().unwrap_or_default()
}

/// Each kind of plan item, with the documents that may be its home and the items' text.
fn items(plan: &WeekPlan) -> Vec<(&'static str, &'static [&'static str], Vec<String>)> {
    let timebox = |text: String| match TIMEBOX.as_ref() {
        Some(t) => t.replace_all(&text, "").into_owned(),
        None => text,
    };
    vec![
        (
            "concept",
            &["theory"],
            plan.concepts.iter().map(|c| c.text.clone()).collect(),
        ),
        (
            "bug",
            &["practical", "answers"],
            plan.bugs
                .iter()
                .map(|b| format!("{} {}", text_of(&b["signal"]), text_of(&b["cause"])))
                .collect(),
        ),
        (
            "defense question",
            &["practical"],
            plan.defense_questions
                .iter()
                .map(|q| text_of(q).to_string())
                .collect(),
        ),
        (
            "measured number",
            &["practical", "answers"],
            plan.measured
                .iter()
                .map(|m| text_of(&m["statement"]).to_string())
                .collect(),
        ),
        (
            "checkpoint item",
            &["practical", "answers"],
            plan.checkpoint["criteria"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|c| {
                    timebox(format!(
                        "{} {}",
                        text_of(&c["criterion"]),
                        text_of(&c["verify"])
                    ))
                })
                .collect(),
        ),
    ]
}

fn rule_data(inputs: &CheckInputs) -> String {
    let items = inputs.plan.as_ref().map(items).unwrap_or_default();
    format!("{SECTION_SHARE} {LINE_SHARE} {COMMON:?} {items:?}")
}

/// The best share of an item's words that one of the units holds.
fn best_share(item: &BTreeSet<String>, units: &[BTreeSet<String>]) -> f64 {
    if item.is_empty() {
        return 1.0;
    }
    units
        .iter()
        .map(|unit| item.intersection(unit).count() as f64 / item.len() as f64)
        .fold(0.0, f64::max)
}

fn run(inputs: &CheckInputs) -> Vec<CheckFinding> {
    let Some(plan) = inputs.plan.as_ref() else {
        return Vec::new();
    };
    let texts: BTreeMap<&str, String> = ["theory", "practical", "answers"]
        .into_iter()
        .filter_map(|kind| inputs.document(kind).map(|text| (kind, text)))
        .collect();
    let mut missing: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (kind, homes, items) in items(plan) {
        let Some(&first) = homes.first().filter(|home| texts.contains_key(*home)) else {
            continue;
        };
        let docs: Vec<Doc<'_>> = homes
            .iter()
            .filter_map(|home| texts.get(home).map(|t| Doc::read(t)))
            .collect();
        let (units, need): (Vec<BTreeSet<String>>, f64) = if kind == "defense question" {
            let lines = docs.iter().flat_map(|d| d.lines.iter());
            let units = lines
                .filter(|l| !l.trim().is_empty())
                .map(|l| tokens(l))
                .collect();
            (units, LINE_SHARE)
        } else {
            let sections = docs.iter().flat_map(|d| {
                d.sections(3)
                    .into_iter()
                    .map(|(_, first, end)| tokens(&d.lines[first..end].join("\n")))
            });
            (sections.collect(), SECTION_SHARE)
        };
        for text in items {
            let best = best_share(&tokens(&text), &units);
            if best < need {
                let short: String = text.chars().take(60).collect();
                missing
                    .entry(first)
                    .or_default()
                    .push(format!("no home for {kind} '{short}' (best {best:.2})"));
            }
        }
    }
    missing
        .into_iter()
        .map(|(document, problems)| CheckFinding {
            document: document.to_string(),
            section: String::new(),
            what: format!("Plan coverage: {}", problems.join("; ")),
            fix: "Give each listed plan item a home: teach the concept, show the bug, ask the defense question, \
                  report the measured number and set the checkpoint item where the plan puts it"
                .to_string(),
        })
        .collect()
}

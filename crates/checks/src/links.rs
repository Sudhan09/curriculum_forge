//! The Links check: every wiki link and file reference resolves, and no web link the replay report checked is dead.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use regex::Regex;
use serde::Deserialize;

use crate::prose::Doc;
use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "links",
    rule: "Every wiki link resolves to this package's documents or files or an earlier week's documents, with the heading \
           or block it names; and no web link is dead by the answer the replay report recorded for it once.",
    source: include_str!("links.rs"),
    rule_data,
    run,
};

/// A wiki link: its target, the heading or block after `#`, and its shown text.
const LINK: &str = r"!?\[\[([^\]|#]*)(?:#([^\]|]*))?(?:\|[^\]]*)?\]\]";
/// Answers that mean a site refused a robot, not that the page is gone (the repo's G4).
const REFUSED: [u16; 3] = [401, 403, 429];
/// The report schema this check reads.
const REPORT_SCHEMA: u32 = 1;

static PATTERNS: LazyLock<Option<(Regex, Regex)>> =
    LazyLock::new(|| Some((Regex::new(LINK).ok()?, Regex::new("`[^`]*`").ok()?)));

/// The parts of replay/report.json this check reads.
#[derive(Deserialize)]
struct Report {
    schema: u32,
    #[serde(default)]
    links: BTreeMap<String, LinkResult>,
}

#[derive(Deserialize)]
struct LinkResult {
    status: u16,
    ok: bool,
}

/// The name a week's document goes by in links: W05's Theory is week05_theory, PF-1's is pf-1_theory.
pub(crate) fn link_name(week: &str, kind: &str) -> String {
    let week = week.to_lowercase();
    let stem = match week.strip_prefix('w') {
        Some(digits) if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) => {
            format!("week{digits}")
        }
        _ => week,
    };
    format!("{stem}_{kind}")
}

/// A heading as links name it: spaces squeezed, case ignored.
fn plain_heading(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// What a link may name inside a document: its headings, and its `^` block ids.
pub(crate) fn anchors(text: &str) -> BTreeSet<String> {
    let doc = Doc::read(text);
    let mut found: BTreeSet<String> = doc
        .heads
        .iter()
        .map(|(_, _, title)| plain_heading(title))
        .collect();
    found.extend(
        text.split_whitespace()
            .filter(|w| w.len() > 1 && w.starts_with('^'))
            .map(str::to_string),
    );
    found
}

fn rule_data(inputs: &CheckInputs) -> String {
    let week = inputs.plan.as_ref().map(|p| p.id.clone());
    format!(
        "{LINK} {REFUSED:?} {REPORT_SCHEMA} {week:?} {:?}",
        inputs.earlier
    )
}

/// What is wrong with one wiki link, if anything.
fn link_problem(
    target: &str,
    sub: &str,
    own: &str,
    documents: &BTreeMap<String, BTreeSet<String>>,
    inputs: &CheckInputs,
) -> Option<String> {
    let name = if target.is_empty() {
        own
    } else {
        target.strip_suffix(".md").unwrap_or(target)
    };
    if let Some(found) = documents.get(name) {
        let named = if sub.starts_with('^') {
            sub.to_string()
        } else {
            plain_heading(sub)
        };
        return (!sub.is_empty() && !found.contains(&named))
            .then(|| format!("no heading '{sub}' in {name}"));
    }
    let file = inputs
        .files
        .keys()
        .any(|path| path == target || path.rsplit('/').next() == Some(target));
    (!file).then(|| format!("no file '{target}'"))
}

/// The dead web links, by the report's answers; none when no link got any answer, as without a network.
fn dead_links(inputs: &CheckInputs) -> BTreeMap<String, String> {
    let Some(report) = serde_json::from_slice::<Report>(&inputs.report)
        .ok()
        .filter(|r| r.schema == REPORT_SCHEMA)
    else {
        return BTreeMap::new();
    };
    if report.links.values().all(|r| r.status == 0) {
        return BTreeMap::new();
    }
    report
        .links
        .into_iter()
        .filter(|(_, r)| !r.ok && !REFUSED.contains(&r.status))
        .map(|(url, r)| {
            let why = if r.status == 0 {
                "no answer".to_string()
            } else {
                format!("status {}", r.status)
            };
            (url, why)
        })
        .collect()
}

fn run(inputs: &CheckInputs) -> Vec<CheckFinding> {
    let Some((link, span)) = PATTERNS.as_ref() else {
        return Vec::new();
    };
    let week = inputs.plan.as_ref().map(|p| p.id.as_str());
    let texts: Vec<(&str, String)> = ["theory", "practical", "answers"]
        .into_iter()
        .filter_map(|kind| inputs.document(kind).map(|text| (kind, text)))
        .collect();
    let own_name = |kind: &str| week.map_or_else(|| kind.to_string(), |w| link_name(w, kind));
    let mut documents = inputs.earlier.clone();
    for (kind, text) in &texts {
        documents.insert(own_name(kind), anchors(text));
    }
    let mut dead = dead_links(inputs);
    let mut problems: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for (kind, text) in &texts {
        let doc = Doc::read(text);
        let own = own_name(kind);
        for (n, line) in doc.lines.iter().enumerate() {
            if doc.in_code(n) {
                continue;
            }
            let prose = span.replace_all(line, "");
            let mut found = Vec::new();
            for caps in link.captures_iter(&prose) {
                let target = caps.get(1).map_or("", |m| m.as_str().trim());
                let sub = caps
                    .get(2)
                    .and_then(|m| m.as_str().split('#').next_back())
                    .unwrap_or("")
                    .trim();
                if let Some(problem) = link_problem(target, sub, &own, &documents, inputs) {
                    let shown = caps.get(0).map_or("", |m| m.as_str());
                    found.push(format!("line {}: {shown}: {problem}", n + 1));
                }
            }
            dead.retain(|url, why| {
                let here = prose.contains(url.as_str());
                if here {
                    found.push(format!("line {}: dead link {url} ({why})", n + 1));
                }
                !here
            });
            if !found.is_empty() {
                problems
                    .entry(((*kind).to_string(), doc.section_of(n)))
                    .or_default()
                    .extend(found);
            }
        }
    }
    problems
        .into_iter()
        .map(|((document, section), list)| CheckFinding {
            document,
            section,
            what: format!("Links: {}", list.join("; ")),
            fix: "Point each listed link at a document, heading or file that exists, and replace each dead web link"
                .to_string(),
        })
        .collect()
}

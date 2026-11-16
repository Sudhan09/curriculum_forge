//! The Template shape check: each document's headings in its template's order, and each Theory concept's shape.

use std::sync::LazyLock;

use regex::Regex;

use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "shape",
    rule: "Each document has its template's headings, in order. Every Theory part has a concept, and each concept is one \
           conversation: no heading inside it, at most three code blocks, and one closing question right before its \
           folded answer, with nothing after that answer but a rule line.",
    source: include_str!("shape.rs"),
    rule_data,
    run,
};

/// The repo's G1 layout for the agreed study_master engine: each document's headings, in order.
const LAYOUT: [(&str, &[&str]); 3] = [
    (
        "theory",
        &[
            r"# (?:Week \d+|P[FR]-\d+) Theory - .+",
            "## Why this week",
            "## Contents",
            "## Part [A-Z] - .+",
            "## Put it together",
            "## Self-test",
        ],
    ),
    (
        "practical",
        &[
            r"# (?:Week \d+|P[FR]-\d+) Practical - .+, .+",
            "## At a glance",
            "## Contents",
            "## Map",
            "## How this works",
            "## Round 0 - The brief",
            "## Round 1 - Build",
            "## Round 2 - Debug round",
            "## Round 3 - Follow-ups",
            "## Round 4 - Mock interview",
            "## Round 5 - Ship and defend",
            "## Practice reps",
            "## Ready when",
            "## Your notes template",
        ],
    ),
    (
        "answers",
        &[
            r"# (?:Week \d+|P[FR]-\d+) Answers",
            "## Interviewer notes",
            "## Part reference notes",
            "## Bug debriefs",
            "## Gauntlet debriefs",
            "## Follow-up answers",
            "## Mock reference",
            "## How these answers were checked",
        ],
    ),
];

/// The line that opens a folded answer on the study_master templates.
const ANSWER: &str = "<details><summary>Answer</summary>";
/// The most code blocks a concept holds: one per idea, three ideas at most.
const CODE_BLOCKS: usize = 3;

/// A document kind's headings, each pattern with its compiled form.
type Layout = (&'static str, Vec<(&'static str, Regex)>);

static PATTERNS: LazyLock<Vec<Layout>> = LazyLock::new(|| {
    LAYOUT
        .iter()
        .map(|(kind, headings)| {
            let compiled = headings
                .iter()
                .filter_map(|h| Regex::new(&format!("^(?:{h})$")).ok().map(|r| (*h, r)))
                .collect();
            (*kind, compiled)
        })
        .collect()
});

fn rule_data(_inputs: &CheckInputs) -> String {
    format!("{LAYOUT:?} {ANSWER} {CODE_BLOCKS}")
}

/// A document's lines, with its headings and fenced blocks found outside code.
struct Doc<'t> {
    lines: Vec<&'t str>,
    /// Line, level and title of each heading.
    heads: Vec<(usize, usize, &'t str)>,
    /// First line, last line and info string of each fenced block.
    blocks: Vec<(usize, usize, &'t str)>,
}

impl<'t> Doc<'t> {
    fn read(text: &'t str) -> Doc<'t> {
        let lines: Vec<&str> = text.lines().collect();
        let (mut heads, mut blocks) = (Vec::new(), Vec::new());
        let mut open: Option<(usize, &str, &str)> = None;
        for (n, line) in lines.iter().enumerate() {
            let trimmed = line.trim_start();
            let fence = ["```", "~~~"].into_iter().find(|f| trimmed.starts_with(f));
            match (open, fence) {
                (Some((start, mark, info)), Some(f)) if f == mark => {
                    blocks.push((start, n, info));
                    open = None;
                }
                (Some(_), _) => {}
                (None, Some(f)) => open = Some((n, f, trimmed[f.len()..].trim())),
                (None, None) => {
                    let level = line.chars().take_while(|c| *c == '#').count();
                    if (1..=6).contains(&level) && line[level..].starts_with(' ') {
                        heads.push((n, level, line[level..].trim()));
                    }
                }
            }
        }
        Doc {
            lines,
            heads,
            blocks,
        }
    }

    /// Each heading of `level` or above, with its first line and the line where the next such heading starts.
    fn sections(&self, level: usize) -> Vec<(&'t str, usize, usize)> {
        let heads: Vec<&(usize, usize, &str)> = self
            .heads
            .iter()
            .filter(|(_, lv, _)| *lv <= level)
            .collect();
        heads
            .iter()
            .enumerate()
            .map(|(k, (at, _, title))| {
                let end = heads.get(k + 1).map_or(self.lines.len(), |h| h.0);
                (*title, *at, end)
            })
            .collect()
    }

    fn in_code(&self, line: usize) -> bool {
        self.blocks
            .iter()
            .any(|(start, end, _)| (*start..=*end).contains(&line))
    }
}

/// A heading pattern as a reader reads it: "# Week N Theory - …".
fn readable(pattern: &str) -> String {
    pattern
        .replace(r"(?:Week \d+|P[FR]-\d+)", "Week N")
        .replace(r"\d+", "N")
        .replace("[A-Z]", "X")
        .replace(".+", "…")
}

/// The template's headings that are missing, then those out of order.
fn layout_problems(doc: &Doc<'_>, layout: &[(&str, Regex)]) -> Vec<String> {
    let titles: Vec<String> = doc
        .heads
        .iter()
        .map(|(_, level, title)| format!("{} {title}", "#".repeat(*level)))
        .collect();
    let mut found = Vec::new();
    let mut problems = Vec::new();
    for (pattern, regex) in layout {
        match titles.iter().position(|t| regex.is_match(t)) {
            Some(at) => found.push((at, *pattern)),
            None => problems.push(format!("no '{}' heading", readable(pattern))),
        }
    }
    for pair in found.windows(2) {
        if let [(before, first), (after, second)] = pair
            && after < before
        {
            problems.push(format!(
                "'{}' comes before '{}'",
                readable(second),
                readable(first)
            ));
        }
    }
    problems
}

/// One concept's problems: a heading inside, too many code blocks, or no single closing question and answer.
fn concept_problems(doc: &Doc<'_>, first: usize, end: usize) -> Vec<String> {
    let mut problems = Vec::new();
    if let Some((_, _, inner)) = doc
        .heads
        .iter()
        .find(|(at, level, _)| (first + 1..end).contains(at) && *level > 3)
    {
        problems.push(format!("a heading inside it ('{inner}')"));
    }
    let inside = |at: &usize| (first + 1..end).contains(at);
    let code = doc
        .blocks
        .iter()
        .filter(|(start, _, info)| inside(start) && info.starts_with("python"))
        .count();
    if code > CODE_BLOCKS {
        problems.push(format!(
            "{code} code blocks, more than its {CODE_BLOCKS} ideas allow"
        ));
    }
    let text: Vec<(usize, &str)> = (first + 1..end)
        .filter(|n| !doc.in_code(*n))
        .map(|n| (n, doc.lines[n].trim()))
        .filter(|(_, line)| !line.is_empty())
        .collect();
    let opens: Vec<usize> = (0..text.len()).filter(|k| text[*k].1 == ANSWER).collect();
    let closes: Vec<usize> = (0..text.len())
        .filter(|k| text[*k].1 == "</details>")
        .collect();
    let ([open], [close]) = (opens.as_slice(), closes.as_slice()) else {
        problems.push(format!(
            "{} folded answers, not one closing question's",
            opens.len()
        ));
        return problems;
    };
    let closed_at = text[*close].0;
    let trailing = text[close + 1..].iter().any(|(_, line)| *line != "---")
        || doc
            .blocks
            .iter()
            .any(|(start, _, _)| inside(start) && *start > closed_at);
    if trailing {
        problems.push("something comes after its closing answer".to_string());
    }
    let asked = open
        .checked_sub(1)
        .is_some_and(|before| text[before].1.ends_with('?'));
    if !asked {
        problems.push("no question right before its folded answer".to_string());
    }
    problems
}

fn finding(kind: &str, section: &str, problems: &[String]) -> CheckFinding {
    CheckFinding {
        document: kind.to_string(),
        section: section.to_string(),
        what: format!("Template shape: {}", problems.join("; ")),
        fix: "Follow the template: its headings in order, a concept in every part, and each concept one \
              conversation that ends on one question and its folded answer"
            .to_string(),
    }
}

fn run(inputs: &CheckInputs) -> Vec<CheckFinding> {
    let mut findings = Vec::new();
    for (kind, layout) in PATTERNS.iter() {
        let Some(text) = inputs.document(kind) else {
            continue;
        };
        let doc = Doc::read(&text);
        let problems = layout_problems(&doc, layout);
        if !problems.is_empty() {
            findings.push(finding(kind, "", &problems));
        }
        if *kind != "theory" {
            continue;
        }
        for (title, first, end) in doc.sections(2) {
            let has_concept = doc.heads.iter().any(|(at, level, h)| {
                (first + 1..end).contains(at) && *level == 3 && h.starts_with("Concept ")
            });
            if title.starts_with("Part ") && !has_concept {
                findings.push(finding(
                    kind,
                    title,
                    &["the part has no concept".to_string()],
                ));
            }
        }
        for (title, first, end) in doc.sections(3) {
            if !title.starts_with("Concept ") {
                continue;
            }
            let problems = concept_problems(&doc, first, end);
            if !problems.is_empty() {
                findings.push(finding(kind, title, &problems));
            }
        }
    }
    findings
}

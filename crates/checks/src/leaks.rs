//! The No answer leaks check: answers stay folded and out of the learner's documents, by the repo's G9.

use std::collections::{BTreeMap, BTreeSet};

use crate::prose::{Doc, callout, quote_depth, unquote};
use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "leaks",
    rule: "Every answer, question and tip callout starts folded; no answer code appears in the Practical; the \
           Practical's bug drills show no cause, fix or guard (the worked story before Bug 1 is exempt) and no filled \
           Cause, Fix or Guard column; a hint shows no code beyond signatures; a bug names its concept only inside \
           its folded hint.",
    source: include_str!("leaks.rs"),
    rule_data,
    run,
};

/// Consecutive code lines that, seen in both documents, show answer code.
const WINDOW: usize = 4;

fn rule_data(_inputs: &CheckInputs) -> String {
    format!("{WINDOW}")
}

/// Whether a code line is a signature a skeleton may show.
fn is_signature(line: &str) -> bool {
    let line = line.trim();
    let starts = ["def ", "async def ", "class ", "@", "import ", "from "];
    starts.iter().any(|s| line.starts_with(s))
        || line == "..."
        || line == "pass"
        || line.starts_with('#')
        || line.split_once(':').is_some_and(|(name, kind)| {
            !name.is_empty()
                && name.chars().all(|c| c.is_alphanumeric() || c == '_')
                && !kind.trim().is_empty()
        })
}

/// A block's code lines, spaces squeezed, without blank lines and signatures.
fn code_lines(doc: &Doc<'_>, start: usize, end: usize, depth: usize) -> Vec<String> {
    (start + 1..end)
        .map(|n| {
            unquote(doc.lines[n], depth)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|l| !l.is_empty() && (!is_signature(l) || inline_body(l)))
        .collect()
}

/// How many brackets a line opens, less those it closes.
fn bracket_balance(line: &str) -> i64 {
    line.chars()
        .map(|c| match c {
            '(' | '[' | '{' => 1,
            ')' | ']' | '}' => -1,
            _ => 0,
        })
        .sum()
}

/// What follows a signature's closing colon on a line, entered at a bracket depth; None while the brackets stay open.
fn after_colon(line: &str, mut depth: i64) -> Option<&str> {
    for (at, c) in line.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ':' if depth == 0 => return Some(line[at + 1..].trim()),
            _ => {}
        }
    }
    None
}

/// The `;`-separated statements of a one-line body, cut at a comment; strings are kept whole.
fn statements(rest: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let (mut start, mut quote): (usize, Option<&str>) = (0, None);
    let mut at = 0;
    while at < rest.len() {
        let tail = &rest[at..];
        if let Some(q) = quote {
            if let Some(escaped) = tail.strip_prefix('\\') {
                at += 1 + escaped.chars().next().map_or(0, char::len_utf8);
                continue;
            }
            if tail.starts_with(q) {
                quote = None;
                at += q.len();
                continue;
            }
        } else if let Some(q) = ["\"\"\"", "\'\'\'", "\"", "\'"]
            .into_iter()
            .find(|q| tail.starts_with(q))
        {
            quote = Some(q);
            at += q.len();
            continue;
        } else if tail.starts_with('#') {
            break;
        } else if tail.starts_with(';') {
            found.push(rest[start..at].trim());
            start = at + 1;
        }
        at += tail.chars().next().map_or(1, char::len_utf8);
    }
    found.push(rest[start..at.min(rest.len())].trim());
    found
}

/// Whether a statement is one string literal, with an optional prefix such as r or b.
fn string_literal(statement: &str) -> bool {
    let text = statement.trim_start_matches(|c: char| "rRbBuU".contains(c));
    let Some(q) = ["\"\"\"", "\'\'\'", "\"", "\'"]
        .into_iter()
        .find(|q| text.starts_with(q))
    else {
        return false;
    };
    let mut at = q.len();
    while at < text.len() {
        let tail = &text[at..];
        if tail.starts_with(q) {
            return at + q.len() == text.len();
        }
        let skip = if tail.starts_with('\\') { 2 } else { 1 };
        at += tail.chars().take(skip).map(char::len_utf8).sum::<usize>();
    }
    false
}

/// Whether the text after a signature's colon is a body: any statement past nothing, `...`, `pass` or a string.
fn is_body(rest: &str) -> bool {
    statements(rest)
        .into_iter()
        .any(|s| !(s.is_empty() || s == "..." || s == "pass" || string_literal(s)))
}

/// Whether a line is a def or class whose body follows its colon on the same line.
fn inline_body(line: &str) -> bool {
    ["def ", "async def ", "class "]
        .iter()
        .any(|s| line.starts_with(s))
        && after_colon(line, 0).is_some_and(is_body)
}

/// The lines of a hint's code that go past signatures, fields, docstrings and `...` bodies.
fn hint_bodies(doc: &Doc<'_>, start: usize, end: usize, depth: usize) -> Vec<usize> {
    let mut found = Vec::new();
    let mut in_docstring = false;
    let mut open_signature = 0;
    for n in start + 1..end {
        let line = unquote(doc.lines[n], depth).trim();
        if open_signature > 0 {
            let entered = open_signature;
            open_signature += bracket_balance(line);
            if open_signature <= 0 && after_colon(line, entered).is_some_and(is_body) {
                found.push(n);
            }
            continue;
        }
        let quotes = line.matches("\"\"\"").count() + line.matches("'''").count();
        if in_docstring || line.starts_with("\"\"\"") || line.starts_with("'''") {
            if quotes % 2 == 1 {
                in_docstring = !in_docstring;
            }
            continue;
        }
        if ["def ", "async def ", "class "]
            .iter()
            .any(|s| line.starts_with(s))
        {
            open_signature = bracket_balance(line).max(0);
            if open_signature == 0 && after_colon(line, 0).is_some_and(is_body) {
                found.push(n);
            }
        } else if !line.is_empty() && !is_signature(line) {
            found.push(n);
        }
    }
    found
}

/// Unfolded answer, question and tip callouts.
fn unfolded(doc: &Doc<'_>) -> Vec<(usize, String)> {
    (0..doc.lines.len())
        .filter(|n| !doc.in_code(*n))
        .filter_map(|n| {
            let body = unquote(doc.lines[n], quote_depth(doc.lines[n]));
            let depth = quote_depth(doc.lines[n]);
            let kind = body.trim_start().strip_prefix("[!")?;
            let (name, rest) = kind.split_once(']')?;
            let name = name.to_lowercase();
            (depth > 0
                && ["success", "question", "tip"].contains(&name.as_str())
                && !rest.starts_with('-'))
            .then(|| {
                (
                    n,
                    format!("line {}: an unfolded [!{name}] shows its answer", n + 1),
                )
            })
        })
        .collect()
}

/// The Practical's own answer content: bug causes, fixes and guards, filled answer columns, and hint code.
fn practical_leaks(doc: &Doc<'_>) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    let round_two = doc
        .sections(2)
        .into_iter()
        .find(|(title, _, _)| *title == "Round 2 - Debug round");
    let bug_one = doc
        .heads
        .iter()
        .find(|(_, _, t)| t.starts_with("Bug 1 - "))
        .map(|h| h.0);
    if let (Some((_, _, end)), Some(first)) = (round_two, bug_one) {
        for n in first..end {
            let body = unquote(doc.lines[n], quote_depth(doc.lines[n])).trim_start();
            let body = body
                .strip_prefix("- ")
                .or_else(|| body.strip_prefix("* "))
                .unwrap_or(body);
            for beat in ["Cause", "Fix", "Guard"] {
                if body.starts_with(&format!("**{beat}:**")) {
                    found.push((
                        n,
                        format!("line {}: a bug's {beat} is answer content", n + 1),
                    ));
                }
            }
        }
    }
    let rows: Vec<(usize, Vec<String>)> = (0..doc.lines.len())
        .filter(|n| !doc.in_code(*n))
        .filter_map(|n| {
            let body = unquote(doc.lines[n], quote_depth(doc.lines[n])).trim();
            body.starts_with('|').then(|| {
                let cells = body
                    .trim_matches('|')
                    .split('|')
                    .map(|c| c.trim().to_string())
                    .collect();
                (n, cells)
            })
        })
        .collect();
    for (k, (at, head)) in rows.iter().enumerate() {
        if k > 0 && rows[k - 1].0 + 1 == *at {
            continue;
        }
        let body: Vec<&Vec<String>> = rows[k + 2.min(rows.len() - k)..]
            .iter()
            .enumerate()
            .take_while(|(i, (n, _))| *n == at + 2 + i)
            .map(|(_, (_, cells))| cells)
            .collect();
        for (c, title) in head.iter().enumerate() {
            let lower = title.to_lowercase();
            let answer_column = lower
                .split(|ch: char| !ch.is_alphanumeric())
                .any(|w| ["cause", "fix", "guard"].contains(&w));
            if answer_column
                && body
                    .iter()
                    .any(|row| row.get(c).is_some_and(|v| !v.is_empty()))
            {
                found.push((
                    *at,
                    format!(
                        "line {}: the table's '{title}' column is answer content",
                        at + 1
                    ),
                ));
            }
        }
    }
    for block in doc
        .blocks
        .iter()
        .filter(|b| b.depth > 0 && b.info == "python")
    {
        if callout(doc, block.start, block.depth) == Some(("tip".to_string(), true)) {
            for n in hint_bodies(doc, block.start, block.end, block.depth) {
                let line: String = unquote(doc.lines[n], block.depth)
                    .trim()
                    .chars()
                    .take(40)
                    .collect();
                found.push((
                    n,
                    format!(
                        "line {}: a hint shows code beyond a signature: '{line}'",
                        n + 1
                    ),
                ));
            }
        }
    }
    for (title, first, end) in doc.sections(3) {
        if !title.starts_with("Bug ") {
            continue;
        }
        for n in first..end {
            let line = doc.lines[n];
            let hinted = (1..=quote_depth(line))
                .any(|depth| callout(doc, n, depth) == Some(("tip".to_string(), true)));
            if !hinted && line.contains("[[") && line.contains("_theory#") {
                found.push((
                    n,
                    format!(
                        "line {}: {title} names its concept outside the folded hint",
                        n + 1
                    ),
                ));
            }
        }
    }
    found
}

/// A block's lines, spaces squeezed, without blank lines; signatures kept.
fn all_lines(doc: &Doc<'_>, start: usize, end: usize, depth: usize) -> Vec<String> {
    (start + 1..end)
        .map(|n| {
            unquote(doc.lines[n], depth)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|l| !l.is_empty())
        .collect()
}

/// Whether a short answer block is a whole definition: a def or class line and a body under WINDOW lines.
fn short_definition(all: &[String], body: &[String]) -> bool {
    !body.is_empty()
        && body.len() < WINDOW
        && all.iter().any(|l| {
            ["def ", "async def ", "class "]
                .iter()
                .any(|s| l.starts_with(s))
        })
}

/// Answer-file code runs that the Practical also shows, outside its debug drills.
fn shown_answer_code(practical: &Doc<'_>, answers: &Doc<'_>) -> Vec<(usize, String)> {
    let drills = practical
        .sections(2)
        .into_iter()
        .find(|(title, _, _)| *title == "Round 2 - Debug round")
        .map_or(0..0, |(_, first, end)| first..end);
    let mut shown: BTreeMap<String, usize> = BTreeMap::new();
    let mut whole: Vec<(usize, Vec<String>)> = Vec::new();
    for block in practical
        .blocks
        .iter()
        .filter(|b| !drills.contains(&b.start))
    {
        let code = code_lines(practical, block.start, block.end, block.depth);
        for run in code.windows(WINDOW) {
            shown.entry(run.join("\n")).or_insert(block.start);
        }
        whole.push((
            block.start,
            all_lines(practical, block.start, block.end, block.depth),
        ));
    }
    let mut found = BTreeSet::new();
    for block in &answers.blocks {
        let code = code_lines(answers, block.start, block.end, block.depth);
        let all = all_lines(answers, block.start, block.end, block.depth);
        let shown_whole = || {
            short_definition(&all, &code)
                .then(|| {
                    whole
                        .iter()
                        .find(|(_, lines)| {
                            lines.windows(all.len()).any(|run| run == all.as_slice())
                        })
                        .map(|(at, _)| at)
                })
                .flatten()
        };
        if let Some(at) = code
            .windows(WINDOW)
            .find_map(|run| shown.get(&run.join("\n")))
            .or_else(shown_whole)
        {
            found.insert((
                *at,
                format!(
                    "line {}: answer code from the answer file's line {}",
                    at + 1,
                    block.start + 1
                ),
            ));
        }
    }
    found.into_iter().collect()
}

fn run(inputs: &CheckInputs) -> Vec<CheckFinding> {
    let mut problems: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    let mut note = |kind: &str, doc: &Doc<'_>, list: Vec<(usize, String)>| {
        for (at, problem) in list {
            problems
                .entry((kind.to_string(), doc.section_of(at)))
                .or_default()
                .push(problem);
        }
    };
    let theory = inputs.document("theory");
    let practical = inputs.document("practical");
    let answers = inputs.document("answers");
    if let Some(text) = &theory {
        let doc = Doc::read(text);
        note("theory", &doc, unfolded(&doc));
    }
    if let Some(text) = &practical {
        let doc = Doc::read(text);
        note("practical", &doc, unfolded(&doc));
        note("practical", &doc, practical_leaks(&doc));
        if let Some(answers) = &answers {
            let shown = shown_answer_code(&doc, &Doc::read(answers));
            note("practical", &doc, shown);
        }
    }
    problems
        .into_iter()
        .map(|((document, section), list)| CheckFinding {
            document,
            section,
            what: format!("No answer leaks: {}", list.join("; ")),
            fix: "Fold every answer, and keep causes, fixes, guards and answer code out of the learner's documents"
                .to_string(),
        })
        .collect()
}

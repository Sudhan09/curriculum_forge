//! The Output replay check: every sample and given test ran, and every shown output matches its run, by G5's rules.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;
use serde::Deserialize;

use crate::prose::{Doc, callout};
use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "replay",
    rule: "Every runnable sample runs, and its shown output matches the real run: an error may show only the end of \
           its traceback, `.../name.py` stands for any path, pytest's progress marks don't count, output said to vary \
           masks its digits, and a session's last output may be left for a folded answer later on. The Practical's \
           given tests pass on the reference build in time, and output in a hardware callout shows no numbers.",
    source: include_str!("replay.rs"),
    rule_data,
    run,
};

/// The parts of replay/report.json this check reads; the runs crate writes it, and checks may not depend on runs.
#[derive(Deserialize)]
struct Report {
    schema: u32,
    #[serde(default)]
    tests: Vec<TestRun>,
    #[serde(default)]
    samples: Vec<SampleRun>,
}

#[derive(Deserialize)]
struct TestRun {
    file: String,
    exit_code: i32,
    timed_out: bool,
}

#[derive(Deserialize)]
struct SampleRun {
    document: String,
    line: usize,
    kind: String,
    shown: Option<String>,
    output: Option<String>,
    failed: bool,
    #[serde(default)]
    varies: bool,
}

/// The report schema this check reads.
const REPORT_SCHEMA: u32 = 1;

/// The first line of a Python traceback.
const TRACEBACK: &str = "Traceback (most recent call last):";

static PROGRESS: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\s*\[\s*\d+%\]\s*$").ok());
static DIGITS: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"[0-9]+").ok());

fn rule_data(_inputs: &CheckInputs) -> String {
    TRACEBACK.to_string()
}

/// A line as compared: no trailing space and no pytest progress mark.
fn plain(line: &str) -> String {
    let line = line.trim_end();
    PROGRESS
        .as_ref()
        .map_or_else(|| line.to_string(), |p| p.replace(line, "").into_owned())
}

/// Whether one shown line stands for one real line: `.../` for any path, and any digits when the output varies.
fn line_matches(shown: &str, real: &str, varies: bool) -> bool {
    let (shown, real) = (plain(shown), plain(real));
    if shown == real {
        return true;
    }
    let mut pattern = regex::escape(&shown).replace(r"\.\.\./", r"(?:\S*/)?");
    if varies && let Some(digits) = DIGITS.as_ref() {
        pattern = digits.replace_all(&pattern, "[0-9]+").into_owned();
    }
    Regex::new(&format!("^{pattern}$")).is_ok_and(|r| r.is_match(&real))
}

/// Whether the shown lines stand for the real ones, in order; a traceback may be shown from any frame on.
fn lines_match(shown: &[&str], real: &[&str], varies: bool) -> bool {
    let (mut i, mut j) = (0, 0);
    while j < real.len() {
        if real[j].trim_end() == TRACEBACK {
            let end = real[j + 1..]
                .iter()
                .position(|l| !l.starts_with(char::is_whitespace))
                .map_or(real.len(), |at| j + at + 2);
            let from_shown =
                i + usize::from(shown.get(i).is_some_and(|s| s.trim_end() == TRACEBACK));
            let rest = &shown[from_shown.min(shown.len())..];
            return (j + 1..end).any(|from| {
                let tail = end - from;
                rest.len() >= tail
                    && rest[..tail]
                        .iter()
                        .zip(&real[from..end])
                        .all(|(s, r)| line_matches(s, r, varies))
                    && lines_match(&rest[tail..], &real[end..], varies)
            });
        }
        if !shown
            .get(i)
            .is_some_and(|s| line_matches(s, real[j], varies))
        {
            return false;
        }
        i += 1;
        j += 1;
    }
    i == shown.len()
}

/// Text as its lines, without trailing blank lines.
fn lines(text: &str) -> Vec<&str> {
    let mut all: Vec<&str> = text.lines().collect();
    while all.last().is_some_and(|l| l.trim().is_empty()) {
        all.pop();
    }
    all
}

/// A session's real transcript without its last statement's output, and that output.
fn last_output_apart(real: &str) -> Option<(Vec<&str>, String)> {
    let all = lines(real);
    let last_prompt = all.iter().rposition(|l| l.starts_with(">>>"))?;
    let end = all[last_prompt + 1..]
        .iter()
        .position(|l| !l.starts_with("..."))
        .map_or(all.len(), |at| last_prompt + 1 + at);
    let output = all[end..].join("\n");
    Some((all[..end].to_vec(), output))
}

/// What is wrong with one sample's run, if anything.
fn sample_problem(sample: &SampleRun, document: &str) -> Option<String> {
    let at = sample.line;
    let Some(real) = sample.output.as_deref() else {
        return Some(format!("line {at}: the sample never ran to its end"));
    };
    let Some(shown) = sample.shown.as_deref() else {
        return sample
            .failed
            .then(|| format!("line {at}: the sample fails"));
    };
    if sample.failed && sample.kind == "session" {
        return Some(format!("line {at}: the session printed past its limit"));
    }
    if lines_match(&lines(shown), &lines(real), sample.varies) {
        return None;
    }
    let left_for_answer = sample.kind == "session"
        && last_output_apart(real).is_some_and(|(before, output)| {
            let later: String = document.lines().skip(at).collect::<Vec<_>>().join("\n");
            !output.trim().is_empty()
                && lines_match(&lines(shown), &before, sample.varies)
                && later.contains(output.trim())
        });
    if left_for_answer {
        return None;
    }
    let differs = lines(shown)
        .iter()
        .zip(lines(real).iter().chain(std::iter::repeat(&"")))
        .position(|(s, r)| !line_matches(s, r, sample.varies))
        .map_or_else(
            || "the run printed more".to_string(),
            |n| format!("its line {} differs", n + 1),
        );
    Some(format!(
        "line {at}: the shown output differs from the run ({differs})"
    ))
}

/// Lines of text inside a hardware callout's text blocks that show a digit.
fn hardware_numbers(text: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let (mut callout, mut fenced) = (false, None::<bool>);
    for (n, raw) in text.lines().enumerate() {
        let quoted = raw.trim_start().strip_prefix('>');
        let Some(body) = quoted.map(str::trim) else {
            callout = false;
            fenced = None;
            continue;
        };
        if body.starts_with("[!") {
            callout = body.to_lowercase().starts_with("[!hardware");
            continue;
        }
        if !callout {
            continue;
        }
        if let Some(info) = body.strip_prefix("```") {
            fenced = match fenced {
                Some(_) => None,
                None => Some(info.trim() == "text"),
            };
            continue;
        }
        if fenced == Some(true) && body.chars().any(|c| c.is_ascii_digit()) {
            found.push(n + 1);
        }
    }
    found
}

/// The first line of each block the lab runs: a closed backtick python or py block, at most one quote deep,
/// outside a hardware callout.
fn runnable(doc: &Doc<'_>) -> Vec<usize> {
    doc.blocks
        .iter()
        .filter(|b| b.closed && b.fence.starts_with('`') && b.depth <= 1)
        .filter(|b| {
            let language = b.info.split_whitespace().next().unwrap_or_default();
            matches!(language.to_lowercase().as_str(), "python" | "py")
        })
        .filter(|b| {
            b.depth == 0 || callout(doc, b.start, 1).is_none_or(|(kind, _)| kind != "hardware")
        })
        .map(|b| b.start)
        .collect()
}

/// A Practical given test: a code/tests/test_*.py file, as the lab runs them.
fn is_given_test(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    path.starts_with("code/tests/") && name.starts_with("test_") && name.ends_with(".py")
}

fn run(inputs: &CheckInputs) -> Vec<CheckFinding> {
    let mut problems: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    let report = if inputs.report.is_empty() {
        None
    } else {
        match serde_json::from_slice::<Report>(&inputs.report)
            .ok()
            .filter(|r| r.schema == REPORT_SCHEMA)
        {
            Some(report) => Some(report),
            None => {
                problems
                    .entry(("practical".to_string(), String::new()))
                    .or_default()
                    .push("the replay report is unreadable".to_string());
                None
            }
        }
    };
    for kind in ["theory", "practical", "answers"] {
        let Some(text) = inputs.document(kind) else {
            continue;
        };
        let doc = Doc::read(&text);
        let path = format!("drafts/{kind}.md");
        let samples: Vec<&SampleRun> = report
            .iter()
            .flat_map(|r| r.samples.iter())
            .filter(|s| s.document == path)
            .collect();
        for start in runnable(&doc) {
            if !samples.iter().any(|s| s.line == start + 1) {
                problems
                    .entry((kind.to_string(), doc.section_of(start)))
                    .or_default()
                    .push(format!("line {}: the sample has no run", start + 1));
            }
        }
        for sample in samples {
            if let Some(problem) = sample_problem(sample, &text) {
                let section = doc.section_of(sample.line.saturating_sub(1));
                problems
                    .entry((kind.to_string(), section))
                    .or_default()
                    .push(problem);
            }
        }
        for line in hardware_numbers(&text) {
            problems
                .entry((kind.to_string(), doc.section_of(line - 1)))
                .or_default()
                .push(format!(
                    "line {line}: output in a hardware callout shows numbers"
                ));
        }
    }
    for file in inputs.files.keys().filter(|path| is_given_test(path)) {
        if !report
            .iter()
            .flat_map(|r| r.tests.iter())
            .any(|t| &t.file == file)
        {
            problems
                .entry(("practical".to_string(), String::new()))
                .or_default()
                .push(format!("the given test {file} has no run"));
        }
    }
    for test in report.iter().flat_map(|r| r.tests.iter()) {
        let problem = if test.timed_out {
            format!("the given test {} runs past its time", test.file)
        } else if test.exit_code != 0 {
            format!("the given test {} fails on the reference build", test.file)
        } else {
            continue;
        };
        problems
            .entry(("practical".to_string(), String::new()))
            .or_default()
            .push(problem);
    }
    problems
        .into_iter()
        .map(|((document, section), list)| CheckFinding {
            document,
            section,
            what: format!("Output replay: {}", list.join("; ")),
            fix: "Make each listed sample run and show exactly what its run prints, and make the given tests pass"
                .to_string(),
        })
        .collect()
}

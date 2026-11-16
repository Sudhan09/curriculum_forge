//! Finds a document's runnable samples, their shown outputs, input files and web links, by the repo's G5 wording.

use std::path::{Component, Path};

/// How a sample runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SampleKind {
    /// A `>>>` session, replayed statement by statement.
    Session(Vec<String>),
    /// A script run in its section's namespace.
    Script,
    /// "Save this as `file`, then run `command`": the code saved as a file, then the command run beside it.
    Command { file: String, command: String },
}

/// One runnable sample: a python block, where it starts, its section, and the output shown after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sample {
    pub line: usize,
    pub section: usize,
    pub kind: SampleKind,
    pub code: String,
    pub shown: Option<String>,
    /// The words before the shown output say it varies ("something like", "will differ"), so its digits are masked.
    pub varies: bool,
}

/// A text block a document names as a file, which the code after it reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputFile {
    pub section: usize,
    pub name: String,
    pub text: String,
}

/// Everything in one document that runs or is fetched.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub samples: Vec<Sample>,
    pub inputs: Vec<InputFile>,
    pub links: Vec<String>,
}

/// One fenced block, with the prose just before it and what holds it.
struct Block {
    line: usize,
    section: usize,
    language: String,
    text: String,
    intro: String,
    /// Paragraphs between the block before it and this one, when that block was code.
    after_code: Option<usize>,
    hardware: bool,
    /// The line of its closing fence, counted from 0.
    end: usize,
}

/// The text inside the backticks right after a marker, as in "Save this as `x.py`".
fn quoted_after<'t>(text: &'t str, marker: &str) -> Option<&'t str> {
    text.match_indices(marker).find_map(|(at, _)| {
        let rest = text[at + marker.len()..].trim_start().strip_prefix('`')?;
        rest.split_once('`').map(|(inside, _)| inside)
    })
}

/// The file a line opens with, as in "`numbers.csv` holds:": a quoted name with an extension, then a space.
fn input_name(line: &str) -> Option<&str> {
    let (name, after) = line.trim_start().strip_prefix('`')?.split_once('`')?;
    let extension = name.rsplit_once('.').map(|(_, e)| e)?;
    let fits = name
        .chars()
        .all(|c| c.is_alphanumeric() || "_./-".contains(c));
    let word = !extension.is_empty() && extension.chars().all(|c| c.is_alphanumeric() || c == '_');
    (fits && word && after.starts_with(char::is_whitespace)).then_some(name)
}

/// A name a document may give a file: relative, with no `..`, so it stays in its work folder.
pub(crate) fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains(['\\', '\0'])
        && Path::new(name)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

/// The prose's web links, outside inline code.
fn prose_links(line: &str, links: &mut Vec<String>) {
    let prose: String = line.split('`').step_by(2).collect::<Vec<_>>().join(" ");
    for (at, _) in prose.match_indices("http") {
        let rest = &prose[at..];
        if !(rest.starts_with("http://") || rest.starts_with("https://")) {
            continue;
        }
        let end = rest
            .find(|c: char| c.is_whitespace() || ")]>\"'".contains(c))
            .unwrap_or(rest.len());
        let link = rest[..end].trim_end_matches(['.', ',', ';', ':']);
        if !links.iter().any(|l| l == link) {
            links.push(link.to_string());
        }
    }
}

/// The document's blocks, with the quote marks of callouts taken off.
fn blocks(text: &str, links: &mut Vec<String>) -> Vec<Block> {
    let mut found = Vec::new();
    let mut section = 0;
    let mut intro: Vec<String> = Vec::new();
    let mut paragraphs = 0;
    let mut in_paragraph = false;
    let mut last_was_code = false;
    let mut callout = String::new();
    let mut open: Option<Block> = None;
    let mut fence_quoted = false;
    for (n, raw) in text.lines().enumerate() {
        let one_level = |raw: &'_ str| {
            raw.trim_start()
                .strip_prefix('>')
                .map(|body| body.strip_prefix(' ').unwrap_or(body).to_string())
        };
        if let Some(block) = open.as_mut() {
            let line = if fence_quoted {
                one_level(raw).unwrap_or_else(|| raw.to_string())
            } else {
                raw.to_string()
            };
            if line.trim_start().starts_with("```") {
                block.end = n;
                found.push(open.take().unwrap_or_else(|| unreachable!()));
                intro.clear();
                paragraphs = 0;
                in_paragraph = false;
            } else {
                block.text.push_str(&line);
                block.text.push('\n');
            }
            continue;
        }
        let quoted = raw.trim_start().starts_with('>');
        if !quoted {
            callout.clear();
        }
        let owned = one_level(raw).unwrap_or_else(|| raw.to_string());
        let line = owned.as_str();
        if quoted && let Some(kind) = line.trim_start().strip_prefix("[!") {
            callout = kind.split(']').next().unwrap_or_default().to_lowercase();
        }
        if let Some(info) = line.trim_start().strip_prefix("```") {
            fence_quoted = quoted;
            let language = info
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_lowercase();
            open = Some(Block {
                line: n + 1,
                section,
                text: String::new(),
                intro: intro.join("\n"),
                after_code: last_was_code.then_some(paragraphs),
                hardware: callout == "hardware",
                end: n,
                language: language.clone(),
            });
            last_was_code = language == "python" || language == "py";
            continue;
        }
        if line.starts_with('#') && line.trim_start_matches('#').starts_with(' ') {
            section += 1;
            intro.clear();
            last_was_code = false;
            continue;
        }
        if line.trim().is_empty() {
            in_paragraph = false;
        } else {
            if !in_paragraph {
                paragraphs += 1;
                in_paragraph = true;
                intro.clear();
            }
            intro.push(line.to_string());
            prose_links(line, links);
        }
    }
    found
}

/// Finds the samples, input files and web links in one document's text.
pub fn find(text: &str) -> Found {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Found::default();
    let mut paired: Option<usize> = None;
    for block in blocks(text, &mut found.links) {
        let python = block.language == "python" || block.language == "py";
        if block.language == "text" {
            let last = block.intro.lines().last().unwrap_or_default();
            if let Some(name) = input_name(last).or_else(|| quoted_after(last, "Save this as")) {
                paired = None;
                if is_plain_name(name) {
                    found.inputs.push(InputFile {
                        section: block.section,
                        name: name.to_string(),
                        text: block.text,
                    });
                }
                continue;
            }
            if let Some(i) = paired
                .take()
                .filter(|_| block.after_code.is_some_and(|p| p <= 1))
            {
                found.samples[i].shown = Some(block.text);
                found.samples[i].varies = varies(&block.intro);
            }
            continue;
        }
        paired = None;
        if !python || block.hardware {
            continue;
        }
        let first = block.text.lines().find(|l| !l.trim().is_empty());
        let saved = quoted_after(&block.intro, "Save this as");
        let command = quoted_after(&block.intro, "run").or(quoted_after(&block.intro, "Run"));
        let kind = match (saved, command) {
            _ if first.is_some_and(|l| l.starts_with(">>>")) => {
                SampleKind::Session(statements(&block.text))
            }
            (Some(file), Some(command)) => SampleKind::Command {
                file: file.to_string(),
                command: command.to_string(),
            },
            _ => SampleKind::Script,
        };
        let session = matches!(kind, SampleKind::Session(_));
        let after = lines
            .get(block.end + 1..lines.len().min(block.end + 4))
            .unwrap_or_default()
            .join("\n");
        found.samples.push(Sample {
            line: block.line,
            section: block.section,
            kind,
            shown: session.then(|| block.text.clone()),
            varies: session && varies(&after),
            code: block.text,
        });
        if !session {
            paired = Some(found.samples.len() - 1);
        }
    }
    found
}

/// Whether prose says the output after it varies, as G5 reads it.
fn varies(prose: &str) -> bool {
    let prose = prose.to_lowercase();
    prose.contains("something like") || prose.contains("will differ")
}

/// A session's statements: each `>>>` line with its `...` lines.
fn statements(text: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for line in text.lines() {
        if let Some(code) = line.strip_prefix(">>>") {
            all.push(code.strip_prefix(' ').unwrap_or(code).to_string() + "\n");
        } else if let (Some(code), Some(last)) = (line.strip_prefix("..."), all.last_mut()) {
            last.push_str(code.strip_prefix(' ').unwrap_or(code));
            last.push('\n');
        }
    }
    all
}

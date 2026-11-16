//! Reads a document's prose: the paragraphs a learner reads, with the headings above them.

/// One paragraph of prose: where it starts, its words' text, and the headings it sits under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Paragraph {
    pub line: usize,
    pub text: String,
    pub h2: String,
    pub h3: String,
    /// It comes before any code, step or rule line in its section: the section's opening.
    pub opening: bool,
}

impl Paragraph {
    /// The section a finding names: the nearest heading above.
    pub fn section(&self) -> &str {
        if self.h3.is_empty() {
            &self.h2
        } else {
            &self.h3
        }
    }
}

/// The words in text: tokens with a letter or digit.
pub(crate) fn words(text: &str) -> usize {
    text.split_whitespace()
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .count()
}

/// The marks that may close a sentence after its stop: bold, italics, quotes and brackets.
const CLOSERS: &[char] = &['*', '_', '"', '\'', ')', ']', '\u{2019}', '\u{201d}'];

/// The text's sentences, ended by ".", "!" or "?", and any closing marks, before a space or the end.
pub(crate) fn sentences(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut start = 0;
    for (at, c) in text.char_indices() {
        if at < start || !matches!(c, '.' | '!' | '?') {
            continue;
        }
        let after = &text[at + 1..];
        let rest = after.trim_start_matches(CLOSERS);
        if rest.is_empty() || rest.starts_with(char::is_whitespace) {
            let end = text.len() - rest.len();
            found.push(&text[start..end]);
            start = end;
        }
    }
    if !text[start..].trim().is_empty() {
        found.push(&text[start..]);
    }
    found
}

/// A line without its quote marks, callout marker and HTML tags; a summary's own text goes too.
fn plain(line: &str) -> String {
    let mut rest = line.trim_start();
    while let Some(after) = rest.strip_prefix('>') {
        rest = after.trim_start();
    }
    if rest.starts_with("[!") {
        rest = rest.split_once(']').map_or("", |(_, after)| after);
        rest = rest.trim_start_matches(['-', '+']);
    }
    let mut out = String::new();
    let mut text = rest;
    while let Some(open) = text.find('<') {
        out.push_str(&text[..open]);
        let tail = &text[open..];
        let Some(close) = tail.find('>') else {
            out.push_str(tail);
            text = "";
            break;
        };
        text = if tail.starts_with("<summary>") {
            tail.find("</summary>")
                .map_or("", |end| &tail[end + "</summary>".len()..])
        } else {
            &tail[close + 1..]
        };
    }
    out.push_str(text);
    out
}

/// The text a reader reads in a line: no code spans, no link targets.
fn readable(line: &str) -> String {
    let no_code: String = line.split('`').step_by(2).collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    let mut rest = no_code.as_str();
    while let Some(at) = rest.find("](") {
        out.push_str(&rest[..at]);
        rest = rest[at + 2..]
            .split_once(')')
            .map_or("", |(_, after)| after);
    }
    out.push_str(rest);
    out
}

fn is_list_item(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("- ")
        || line.starts_with("* ")
        || line.starts_with("+ ")
        || line
            .split_once(". ")
            .is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// Whether a line is a short instruction that never counts: a step label, Write: or Done when:.
fn is_instruction(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("**Step ") || line.starts_with("Write:") || line.starts_with("Done when:")
}

/// Every prose paragraph of a Markdown document; code, output, tables, headings, list items and instructions are left out.
pub(crate) fn paragraphs(document: &str) -> Vec<Paragraph> {
    let mut found = Vec::new();
    let (mut h2, mut h3) = (String::new(), String::new());
    let mut opening = true;
    let doc = Doc::read(document);
    let mut in_list = false;
    let mut current: Option<Paragraph> = None;
    let end = |current: &mut Option<Paragraph>, found: &mut Vec<Paragraph>| {
        if let Some(p) = current.take().filter(|p| words(&p.text) > 0) {
            found.push(p);
        }
    };
    for (n, raw) in document.lines().enumerate() {
        let line = plain(raw);
        let trimmed = line.trim();
        if doc.in_code(n) {
            if doc.blocks.iter().any(|b| b.start == n) {
                end(&mut current, &mut found);
                opening = false;
            }
            continue;
        }
        if trimmed.starts_with('#') && trimmed.trim_start_matches('#').starts_with(' ') {
            end(&mut current, &mut found);
            let level = trimmed.chars().take_while(|c| *c == '#').count();
            let title = trimmed.trim_start_matches('#').trim().to_string();
            match level {
                1 | 2 => (h2, h3) = (title, String::new()),
                _ => h3 = title,
            }
            opening = true;
            in_list = false;
            continue;
        }
        if trimmed.is_empty() {
            end(&mut current, &mut found);
            in_list = false;
            continue;
        }
        if trimmed.chars().all(|c| matches!(c, '-' | '*' | '_')) && trimmed.len() >= 3 {
            end(&mut current, &mut found);
            opening = false;
            continue;
        }
        if trimmed.starts_with('|') || is_instruction(trimmed) {
            end(&mut current, &mut found);
            if is_instruction(trimmed) {
                opening = false;
            }
            continue;
        }
        if is_list_item(trimmed) || (in_list && raw.starts_with(' ')) {
            end(&mut current, &mut found);
            in_list = true;
            continue;
        }
        let text = readable(trimmed);
        match current.as_mut() {
            Some(p) => {
                p.text.push(' ');
                p.text.push_str(&text);
            }
            None => {
                current = Some(Paragraph {
                    line: n + 1,
                    text,
                    h2: h2.clone(),
                    h3: h3.clone(),
                    opening,
                });
            }
        }
    }
    end(&mut current, &mut found);
    found
}

/// A line's quote depth: how many `>` marks open it.
pub(crate) fn quote_depth(line: &str) -> usize {
    line.chars()
        .take_while(|c| *c == '>' || c.is_whitespace())
        .filter(|c| *c == '>')
        .count()
}

/// A line without its first `depth` quote marks.
pub(crate) fn unquote(line: &str, depth: usize) -> &str {
    let mut rest = line;
    for _ in 0..depth {
        let Some(after) = rest.trim_start().strip_prefix('>') else {
            return rest;
        };
        rest = after.strip_prefix(' ').unwrap_or(after);
    }
    rest
}

/// The callout a quoted line sits in at a depth: its type and whether it starts folded.
pub(crate) fn callout(doc: &Doc<'_>, line: usize, depth: usize) -> Option<(String, bool)> {
    (0..=line)
        .rev()
        .take_while(|n| quote_depth(doc.lines[*n]) >= depth)
        .find_map(|n| {
            let body = unquote(doc.lines[n], depth - 1)
                .trim_start()
                .strip_prefix('>')?
                .trim_start();
            let kind = body.strip_prefix("[!")?;
            let (name, rest) = kind.split_once(']')?;
            Some((name.to_lowercase(), rest.starts_with('-')))
        })
}

/// One fenced block: its opening line, its closing fence's line (or, left open, the first line past it), its info
/// string, the quote depth it sits at, and whether a fence closed it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Block<'t> {
    pub start: usize,
    pub end: usize,
    pub info: &'t str,
    pub depth: usize,
    pub closed: bool,
    /// The opening fence: three or more backticks or tildes.
    pub fence: &'t str,
}

impl Block<'_> {
    /// Whether a line is part of the block, its fences included.
    pub fn contains(&self, line: usize) -> bool {
        line >= self.start && (line < self.end || (self.closed && line == self.end))
    }
}

/// Whether a line closes a block opened by this fence: the same mark, at least as long, and nothing else.
fn closes(line: &str, fence: &str) -> bool {
    let line = line.trim();
    let mark = fence.chars().next().unwrap_or('`');
    line.len() >= fence.len() && line.chars().all(|c| c == mark)
}

/// A document's lines, with its headings outside code and its fenced blocks, in callouts too.
pub(crate) struct Doc<'t> {
    pub lines: Vec<&'t str>,
    /// Line, level and title of each heading.
    pub heads: Vec<(usize, usize, &'t str)>,
    pub blocks: Vec<Block<'t>>,
}

impl<'t> Doc<'t> {
    pub fn read(text: &'t str) -> Doc<'t> {
        let lines: Vec<&str> = text.lines().collect();
        let (mut heads, mut blocks) = (Vec::new(), Vec::new());
        let mut open: Option<(usize, &str, &str, usize)> = None;
        for (n, line) in lines.iter().enumerate() {
            if let Some((start, fence, info, depth)) = open {
                if depth > 0 && quote_depth(line) < depth {
                    blocks.push(Block {
                        start,
                        end: n,
                        info,
                        depth,
                        closed: false,
                        fence,
                    });
                    open = None;
                } else {
                    if closes(unquote(line, depth), fence) {
                        blocks.push(Block {
                            start,
                            end: n,
                            info,
                            depth,
                            closed: true,
                            fence,
                        });
                        open = None;
                    }
                    continue;
                }
            }
            let depth = quote_depth(line);
            let body = unquote(line, depth).trim_start();
            if let Some(mark) = ["```", "~~~"].into_iter().find(|f| body.starts_with(f)) {
                let fence =
                    &body[..body.len() - body.trim_start_matches(mark.as_bytes()[0] as char).len()];
                open = Some((n, fence, body[fence.len()..].trim(), depth));
                continue;
            }
            let level = line.chars().take_while(|c| *c == '#').count();
            if depth == 0 && (1..=6).contains(&level) && line[level..].starts_with(' ') {
                heads.push((n, level, line[level..].trim()));
            }
        }
        if let Some((start, fence, info, depth)) = open {
            blocks.push(Block {
                start,
                end: lines.len(),
                info,
                depth,
                closed: false,
                fence,
            });
        }
        Doc {
            lines,
            heads,
            blocks,
        }
    }

    /// Each heading of `level` or above, with its first line and the line where the next such heading starts.
    pub fn sections(&self, level: usize) -> Vec<(&'t str, usize, usize)> {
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

    pub fn in_code(&self, line: usize) -> bool {
        self.blocks.iter().any(|b| b.contains(line))
    }

    /// The title of the nearest heading at level 3 or above at or before a line, as a finding's section.
    pub fn section_of(&self, line: usize) -> String {
        self.heads
            .iter()
            .rev()
            .find(|(at, level, _)| *at <= line && *level <= 3)
            .map(|(_, _, title)| (*title).to_string())
            .unwrap_or_default()
    }
}

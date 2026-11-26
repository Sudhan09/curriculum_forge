//! Renders the reading page and checks the assembled page before anything may deliver it.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use course::{Course, PackageId};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use recording::{EXACT, RecordedRun, large_number};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// The built visualization script, embedded so the page loads nothing from outside.
const SCRIPT: &str = include_str!("../../../web/dist/forge-visualizations.js");

/// The page's own styles.
const STYLE: &str = "body{max-width:48rem;margin:2rem auto;padding:0 1rem;font:16px/1.6 system-ui,sans-serif}\
pre{overflow-x:auto;padding:.75rem;background:#f4f4f4}section{margin-bottom:3rem}\
figure.visualization{margin:1.5rem 0}figure.visualization svg{width:100%;height:auto}\
.controls{display:flex;gap:.5rem;align-items:center;flex-wrap:wrap;margin-top:.5rem}";

/// The visualization types the shipped script draws; a test keeps it equal to web/src/index.ts.
pub const DRAWN: [&str; 5] = ["P02", "P03", "P04", "P19", "P26"];

/// The flow map, which every Practical part carries.
const FLOW_MAP: &str = "P26";

/// The info string that marks a fenced block as a visualization.
const VISUALIZATION: &str = "visualization";

/// One visualization a document asks for: its document, its number there, the Practical part it sits in and its text.
struct Asked {
    document: &'static str,
    number: usize,
    part: Option<usize>,
    text: String,
}

impl Asked {
    fn place(&self) -> String {
        format!(
            "visualization {} in the {} document",
            self.number, self.document
        )
    }
}

/// One role a drawn type reads: its name, the value name the script reads when a block names none, and whether it's needed.
struct Role {
    name: &'static str,
    default: Option<&'static str>,
    needed: bool,
}

const fn role(name: &'static str, default: Option<&'static str>, needed: bool) -> Role {
    Role {
        name,
        default,
        needed,
    }
}

/// What each drawn type is called and the roles it reads, with the script's own defaults.
fn roles(kind: &str) -> (&'static str, &'static [Role]) {
    const P02: [Role; 3] = [
        role("state", Some("state"), true),
        role("event", None, false),
        role("guard", None, false),
    ];
    const P04: [Role; 3] = [
        role("capacity", Some("capacity"), true),
        role("used", None, false),
        role("free", None, false),
    ];
    const P19: [Role; 5] = [
        role("vectors", Some("vectors"), true),
        role("query", Some("query"), true),
        role("distances", None, false),
        role("neighbours", None, false),
        role("metric", None, false),
    ];
    match kind {
        "P02" => ("state and transition map", &P02),
        "P03" => ("time lanes", &[]),
        "P04" => ("resource boxes", &P04),
        "P19" => ("vector neighbours", &P19),
        "P26" => ("flow map", &[]),
        _ => ("", &[]),
    }
}

/// The fields a visualization block may hold.
const FIELDS: [&str; 5] = ["type", "recording", "topic", "function", "values"];

/// A map topic's number, such as W03.3: the first word of its title.
fn topic_number(topic: &course::TopicPictures) -> &str {
    topic.topic.split_whitespace().next().unwrap_or_default()
}

/// What the writers need to place a package's pictures: each topic's types by document, and what each type reads.
pub fn pictures(course: &Course, id: &PackageId) -> Value {
    let topics: Vec<Value> = course
        .pictures(id)
        .iter()
        .map(|t| json!({"number": topic_number(t), "topic": t.topic, "theory": t.theory, "practical": t.practical}))
        .collect();
    let types: serde_json::Map<String, Value> = DRAWN
        .iter()
        .map(|kind| {
            let (name, reads) = roles(kind);
            let reads: Vec<Value> = reads
                .iter()
                .map(|r| json!({"role": r.name, "default": r.default, "needed": r.needed}))
                .collect();
            ((*kind).to_string(), json!({"name": name, "reads": reads}))
        })
        .collect();
    json!({
        "topics": topics,
        "flow_map": FLOW_MAP,
        "types": types,
        "rules": [
            "P04's capacity may be a fixed number written as text, such as \"3\", instead of a value name, and it needs one of used or free.",
            "A picture reads its values from one call: the block's function, else the first call that records its first value.",
        ],
    })
}

/// A problem with the assembled page; it becomes a normal finding and goes through fixing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageFinding(pub String);

pub use package::VerifiedPage;

fn sha256_base64(text: &str) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let digest = Sha256::digest(text.as_bytes());
    let mut out = String::new();
    for chunk in digest.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The content security policy: nothing by default, only the shipped script and styles by hash.
pub fn policy() -> String {
    format!(
        "default-src 'none'; script-src 'sha256-{}'; style-src 'sha256-{}'; img-src data:; base-uri 'none'; form-action 'none'",
        sha256_base64(SCRIPT),
        sha256_base64(STYLE)
    )
}

/// The bare tags that fold an answer, which raw HTML may keep.
const FOLDS: [&str; 4] = ["<details>", "</details>", "<summary>", "</summary>"];

/// Raw HTML as text, unless every tag in it is a bare details or summary tag, so no fold hides in other markup.
fn folded_html(text: &str) -> String {
    let mut out = String::new();
    let mut at = 0;
    while let Some(open) = text[at..].find('<').map(|n| at + n) {
        let Some(tag) = FOLDS.iter().find(|tag| {
            text[open..]
                .get(..tag.len())
                .is_some_and(|t| t.eq_ignore_ascii_case(tag))
        }) else {
            return escape(text);
        };
        out.push_str(&escape(&text[at..open]));
        out.push_str(tag);
        at = open + tag.len();
    }
    out.push_str(&escape(&text[at..]));
    out
}

/// A callout's first line, such as `[!tip]- A hint`: its kind, whether it starts folded, and its title.
fn callout(line: &str) -> Option<(&str, bool, &str)> {
    let (kind, after) = line.strip_prefix("[!")?.split_once(']')?;
    if kind.is_empty()
        || !kind
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
    {
        return None;
    }
    let (folded, title) = match after.as_bytes().first() {
        Some(b'-') => (true, &after[1..]),
        Some(b'+') => (false, &after[1..]),
        _ => (false, after),
    };
    Some((kind, folded, title.trim()))
}

/// Turns each callout block quote into a details element, closed when its marker ends in a minus sign.
fn fold_callouts(events: Vec<Event<'_>>) -> Vec<Event<'_>> {
    let mut out = Vec::new();
    let mut quotes: Vec<bool> = Vec::new();
    let mut at = 0;
    while let Some(event) = events.get(at) {
        match event {
            Event::Start(Tag::BlockQuote(_)) => {
                let mut first = String::new();
                let mut next = at + 2;
                if matches!(events.get(at + 1), Some(Event::Start(Tag::Paragraph))) {
                    while let Some(Event::Text(text)) = events.get(next) {
                        first.push_str(text);
                        next += 1;
                    }
                }
                let Some((kind, folded, title)) = callout(&first) else {
                    quotes.push(false);
                    out.push(event.clone());
                    at += 1;
                    continue;
                };
                let open = if folded {
                    "<details>"
                } else {
                    "<details open>"
                };
                out.push(Event::Html(format!("{open}<summary>").into()));
                let title = if title.is_empty() { kind } else { title };
                out.push(Event::Text(title.to_string().into()));
                while let Some(rest) = events.get(next) {
                    if matches!(
                        rest,
                        Event::SoftBreak | Event::HardBreak | Event::End(TagEnd::Paragraph)
                    ) {
                        break;
                    }
                    out.push(rest.clone());
                    next += 1;
                }
                out.push(Event::Html("</summary>\n".into()));
                match events.get(next) {
                    Some(Event::End(TagEnd::Paragraph)) => next += 1,
                    Some(_) => {
                        out.push(Event::Start(Tag::Paragraph));
                        next += 1;
                    }
                    None => {}
                }
                quotes.push(true);
                at = next;
                continue;
            }
            Event::End(TagEnd::BlockQuote(_)) if quotes.pop() == Some(true) => {
                out.push(Event::Html("</details>\n".into()));
            }
            other => out.push(other.clone()),
        }
        at += 1;
    }
    out
}

/// Markdown to HTML with raw HTML shown as text, callouts folded, images as their alt text and visualization blocks as figures.
fn render(
    markdown: &str,
    document: &'static str,
    anchors: &Anchors,
    asked: &mut Vec<Asked>,
    parts: &mut Vec<(&'static str, String)>,
) -> String {
    let markdown = wiki_links(markdown, document, anchors);
    let mut ids = anchors
        .ids
        .get(document)
        .map(|ids| ids.iter())
        .into_iter()
        .flatten();
    let mut parsed = Vec::new();
    let mut html_block: Option<String> = None;
    for event in Parser::new_ext(
        &markdown,
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH,
    ) {
        match event {
            Event::Start(Tag::HtmlBlock) => html_block = Some(String::new()),
            Event::Html(text) if html_block.is_some() => {
                html_block.get_or_insert_default().push_str(&text);
            }
            Event::End(TagEnd::HtmlBlock) => {
                let block = html_block.take().unwrap_or_default();
                parsed.push(Event::Html(folded_html(&block).into()));
            }
            Event::Html(text) | Event::InlineHtml(text) => {
                parsed.push(Event::Html(folded_html(&text).into()));
            }
            Event::Start(Tag::Heading {
                level,
                classes,
                attrs,
                ..
            }) => parsed.push(Event::Start(Tag::Heading {
                level,
                id: ids.next().map(|id| id.clone().into()),
                classes,
                attrs,
            })),
            other => parsed.push(other),
        }
    }
    let mut events = Vec::new();
    let mut in_image = 0_u32;
    let mut block: Option<String> = None;
    let mut heading: Option<String> = None;
    let mut part: Option<usize> = None;
    for event in fold_callouts(parsed) {
        match event {
            Event::Start(Tag::Image { .. }) => in_image += 1,
            Event::End(TagEnd::Image) => in_image = in_image.saturating_sub(1),
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                if info.trim() == VISUALIZATION =>
            {
                block = Some(String::new());
            }
            Event::End(TagEnd::CodeBlock) if block.is_some() => {
                let n = asked.len();
                asked.push(Asked {
                    document,
                    number: asked.iter().filter(|a| a.document == document).count() + 1,
                    part,
                    text: block.take().unwrap_or_default(),
                });
                events.push(Event::Html(
                    format!("<figure class=\"visualization\" data-entry=\"{n}\"></figure>\n")
                        .into(),
                ));
            }
            Event::Text(text) if block.is_some() => {
                if let Some(body) = block.as_mut() {
                    body.push_str(&text);
                }
            }
            start @ Event::Start(Tag::Heading {
                level: HeadingLevel::H2,
                ..
            }) => {
                heading = Some(String::new());
                events.push(start);
            }
            end @ Event::End(TagEnd::Heading(HeadingLevel::H2)) => {
                let title = heading.take().unwrap_or_default();
                let title = title.trim();
                part = None;
                if title.starts_with("Part ") && title != "Part reference notes" {
                    part = Some(parts.len());
                    parts.push((document, title.to_string()));
                }
                events.push(end);
            }
            Event::Text(text) if heading.is_some() => {
                if let Some(title) = heading.as_mut() {
                    title.push_str(&text);
                }
                events.push(Event::Text(text));
            }
            other => events.push(other),
        }
    }
    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());
    out
}

/// Every heading's id on the page, by document in reading order, and what a wiki link may name to reach it.
struct Anchors {
    ids: BTreeMap<&'static str, Vec<String>>,
    names: BTreeMap<&'static str, BTreeMap<String, String>>,
    /// The name the week's documents go by in links, such as week03; none accepts any.
    stem: Option<String>,
}

impl Anchors {
    fn of(documents: &BTreeMap<String, String>, id: Option<&PackageId>) -> Anchors {
        let mut anchors = Anchors {
            ids: BTreeMap::new(),
            names: BTreeMap::new(),
            stem: id.map(|id| link_stem(id.as_str())),
        };
        for kind in course::DOCUMENT_KINDS {
            let text = documents.get(kind).map(String::as_str).unwrap_or_default();
            let (mut ids, mut names) = (Vec::new(), BTreeMap::new());
            let mut title: Option<String> = None;
            for event in
                Parser::new_ext(text, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH)
            {
                match event {
                    Event::Start(Tag::Heading { .. }) => title = Some(String::new()),
                    Event::Text(t) | Event::Code(t) if title.is_some() => {
                        title.get_or_insert_default().push_str(&t);
                    }
                    Event::End(TagEnd::Heading(_)) => {
                        let title = title.take().unwrap_or_default();
                        let mut id = format!("{kind}-{}", slug(&title));
                        let mut n = 1;
                        while ids.contains(&id) {
                            n += 1;
                            id = format!("{kind}-{}-{n}", slug(&title));
                        }
                        names.entry(plain(&title)).or_insert_with(|| id.clone());
                        names.entry(slug(&title)).or_insert_with(|| id.clone());
                        ids.push(id);
                    }
                    _ => {}
                }
            }
            anchors.ids.insert(kind, ids);
            anchors.names.insert(kind, names);
        }
        anchors
    }

    /// The id a wiki link's target reaches from a document, if this page holds it.
    fn reach(&self, from: &'static str, target: &str) -> Option<String> {
        let (name, heading) = target.split_once('#').unwrap_or((target, ""));
        let kind = if name.is_empty() {
            from
        } else {
            let (stem, kind) = name.strip_suffix(".md").unwrap_or(name).rsplit_once('_')?;
            let ok = self
                .stem
                .as_deref()
                .is_none_or(|s| s.eq_ignore_ascii_case(stem));
            course::DOCUMENT_KINDS
                .into_iter()
                .find(|k| ok && k.eq_ignore_ascii_case(kind))?
        };
        if heading.is_empty() {
            return Some(kind.to_string());
        }
        let names = self.names.get(kind)?;
        names
            .get(&plain(heading))
            .or_else(|| names.get(&slug(heading)))
            .cloned()
    }
}

/// The name a week goes by in links: W05 is week05, PF-1 is pf-1.
fn link_stem(week: &str) -> String {
    let week = week.to_lowercase();
    match week.strip_prefix('w') {
        Some(digits) if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) => {
            format!("week{digits}")
        }
        _ => week,
    }
}

/// A heading as a link names it: spaces squeezed, case ignored.
fn plain(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// A heading's text as an id: lower case, each space a -, and only letters, digits, - and _ kept.
fn slug(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_ascii_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// The markdown with each wiki link outside code made a link to its heading's id, or its text when the page lacks it.
fn wiki_links(markdown: &str, from: &'static str, anchors: &Anchors) -> String {
    let mut out = String::with_capacity(markdown.len());
    let mut fence: Option<String> = None;
    for line in markdown.split_inclusive('\n') {
        let start = line.trim_start();
        let marker: String = start
            .chars()
            .take_while(|c| *c == '`' || *c == '~')
            .collect();
        if let Some(open) = &fence {
            if start.starts_with(open.as_str())
                && start.trim_end().chars().all(|c| c == '`' || c == '~')
            {
                fence = None;
            }
            out.push_str(line);
            continue;
        }
        if marker.len() >= 3 && line.len() - start.len() < 4 {
            fence = Some(marker);
            out.push_str(line);
            continue;
        }
        out.push_str(&wiki_line(line, from, anchors));
    }
    out
}

/// One line's wiki links outside inline code, each as a markdown link or its plain text.
fn wiki_line(line: &str, from: &'static str, anchors: &Anchors) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while !rest.is_empty() {
        let ticks = rest.chars().take_while(|c| *c == '`').count();
        if ticks > 0 {
            let run = &rest[..ticks];
            let end = rest[ticks..]
                .find(run)
                .map_or(rest.len(), |n| ticks + n + ticks);
            out.push_str(&rest[..end]);
            rest = &rest[end..];
            continue;
        }
        if let Some(inner) = rest
            .strip_prefix("[[")
            .and_then(|r| r.split_once("]]").map(|(i, _)| i))
            .filter(|inner| !inner.contains('['))
        {
            let target = inner.split_once('|').map_or(inner, |(t, _)| t).trim();
            let shown = inner.split_once('|').map_or_else(
                || target.rsplit_once('#').map_or(target, |(_, h)| h),
                |(_, alias)| alias,
            );
            let shown = shown.trim().replace('[', "\\[").replace(']', "\\]");
            match anchors.reach(from, target) {
                Some(id) => {
                    let _written = write!(out, "[{shown}](#{id})");
                }
                None => out.push_str(&shown),
            }
            rest = &rest[2 + inner.len() + 2..];
            continue;
        }
        let c = rest.chars().next().unwrap_or_default();
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Renders the three documents into one page, then verifies it; a page with no package carries no recordings.
pub fn build(
    course: &Course,
    documents: &BTreeMap<String, String>,
) -> Result<VerifiedPage, Vec<PageFinding>> {
    build_package(course, None, documents, &BTreeMap::new())
}

/// Renders a package's documents with their visualizations and recorded runs, then verifies the assembled page.
pub fn build_package(
    course: &Course,
    id: Option<&PackageId>,
    documents: &BTreeMap<String, String>,
    runs: &BTreeMap<String, Vec<u8>>,
) -> Result<VerifiedPage, Vec<PageFinding>> {
    let mut body = String::new();
    let mut asked = Vec::new();
    let mut parts = Vec::new();
    let anchors = Anchors::of(documents, id);
    for kind in course::DOCUMENT_KINDS {
        let text = documents.get(kind).map(String::as_str).unwrap_or_default();
        let _written = write!(
            body,
            "<section id=\"{kind}\">\n{}</section>\n",
            render(text, kind, &anchors, &mut asked, &mut parts)
        );
    }
    let mut recorded: BTreeMap<String, Vec<(RecordedRun, Option<String>)>> = BTreeMap::new();
    for bytes in runs.values() {
        if let Ok(run) = RecordedRun::parse(bytes) {
            let large = large_number(&String::from_utf8_lossy(bytes));
            recorded
                .entry(run.entry.clone())
                .or_default()
                .push((run, large));
        }
    }
    let recorded: BTreeMap<String, Result<(RecordedRun, Option<String>), usize>> = recorded
        .into_iter()
        .map(|(entry, mut found)| match (found.pop(), found.len()) {
            (Some(run), 0) => (entry, Ok(run)),
            (_, more) => (entry, Err(more + 1)),
        })
        .collect();
    let (entries, mut findings) = visualizations(&asked, &recorded);
    if let Some(id) = id {
        findings.extend(manifest(course, id, &asked, &entries, &parts));
    }
    let named: BTreeMap<&str, &RecordedRun> = entries
        .iter()
        .filter_map(|e| e["recording"].as_str())
        .filter_map(|name| Some((name, &recorded.get(name)?.as_ref().ok()?.0)))
        .collect();
    let data = json!({ "entries": entries, "runs": named });
    let data = serde_json::to_string(&data)
        .unwrap_or_default()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026");
    let page = format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
<meta http-equiv=\"Content-Security-Policy\" content=\"{}\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>{STYLE}</style>\n</head>\n\
<body>\n{body}<script type=\"application/json\" id=\"forge-data\">{data}</script>\n<script>{SCRIPT}</script>\n</body>\n</html>\n",
        policy(),
        escape(&course.settings().name)
    );
    findings.extend(verify(&page, documents));
    if findings.is_empty() {
        Ok(VerifiedPage::sealed_by_page(page.into_bytes()))
    } else {
        Err(findings)
    }
}

/// Checks the assembled page: the policy is present, nothing outside is loaded, and every document is there.
pub fn verify(page: &str, documents: &BTreeMap<String, String>) -> Vec<PageFinding> {
    let mut findings = Vec::new();
    if !page.contains(&format!("content=\"{}\"", policy())) {
        findings.push(PageFinding(
            "the page lacks its content security policy".to_string(),
        ));
    }
    // The shipped script's own text may hold '<'; only the page around it is scanned for tags.
    let lower = page.replace(SCRIPT, "").to_ascii_lowercase();
    let tags: Vec<&str> = lower
        .split('<')
        .skip(1)
        .filter_map(|rest| rest.split_once('>').map(|(tag, _)| tag))
        .collect();
    let raw_elements = ["link", "img", "iframe", "object", "embed", "base", "frame"];
    for tag in &tags {
        let name = tag.split_whitespace().next().unwrap_or_default();
        let loads = [" src=", " srcset=", " poster=", " data=", " style="]
            .iter()
            .any(|attribute| tag.contains(attribute));
        if loads || raw_elements.contains(&name) {
            findings.push(PageFinding(format!(
                "the page holds an outside reference or raw element: <{tag}>"
            )));
        }
    }
    let styles = lower
        .split("<style")
        .skip(1)
        .filter_map(|rest| rest.split_once("</style>").map(|(style, _)| style));
    if styles
        .into_iter()
        .any(|style| style.contains("url(") || style.contains("@import"))
    {
        findings.push(PageFinding(
            "the page's styles load something from outside".to_string(),
        ));
    }
    let scripts = tags
        .iter()
        .filter(|tag| tag.split_whitespace().next() == Some("script"))
        .filter(|tag| !tag.contains("type=\"application/json\""))
        .count();
    if scripts != 1 {
        findings.push(PageFinding(
            "the page must hold exactly one script: the shipped visualization script".to_string(),
        ));
    }
    for kind in course::DOCUMENT_KINDS {
        if documents.get(kind).is_none_or(|t| t.trim().is_empty()) {
            findings.push(PageFinding(format!(
                "the {kind} document is missing from the page"
            )));
        }
    }
    findings
}

/// Each asked-for visualization as a manifest entry, null when its block is no entry, and what is wrong with each.
fn visualizations(
    asked: &[Asked],
    recorded: &BTreeMap<String, Result<(RecordedRun, Option<String>), usize>>,
) -> (Vec<Value>, Vec<PageFinding>) {
    let mut findings = Vec::new();
    let mut entries = Vec::new();
    let mut too_large = std::collections::BTreeSet::new();
    for one in asked {
        let place = one.place();
        let entry: Value = serde_json::from_str(&one.text).unwrap_or(Value::Null);
        let (Some(kind), Some(name)) = (entry["type"].as_str(), entry["recording"].as_str()) else {
            findings.push(PageFinding(format!(
                "{place} isn't valid: it needs JSON with a type and a recording"
            )));
            entries.push(Value::Null);
            continue;
        };
        for field in entry.as_object().into_iter().flat_map(|o| o.keys()) {
            if !FIELDS.contains(&field.as_str()) {
                findings.push(PageFinding(format!(
                    "{place} has a field {field}, which a visualization block doesn't take"
                )));
            }
        }
        for field in ["topic", "function"] {
            if entry.get(field).is_some_and(|v| !v.is_string()) {
                findings.push(PageFinding(format!("{place}'s {field} must be text")));
            }
        }
        if !DRAWN.contains(&kind) {
            findings.push(PageFinding(format!(
                "{place} is {kind}, which the page can't draw yet"
            )));
        }
        match recorded.get(name) {
            None => findings.push(PageFinding(format!(
                "{place} names recording {name}, which the package hasn't recorded"
            ))),
            Some(Err(runs)) => findings.push(PageFinding(format!(
                "{place} names recording {name}, which the package recorded {runs} times, so the page can't tell which run it means"
            ))),
            Some(Ok((run, large))) => {
                if DRAWN.contains(&kind) {
                    findings.extend(bindings(&place, kind, name, &entry, run));
                }
                if let Some(number) = large
                    && too_large.insert(name.to_string())
                {
                    findings.push(PageFinding(format!(
                        "recording {name} holds the whole number {number}, which the page can't show exactly; keep \
                         numbers past {EXACT} out of the run a picture reads"
                    )));
                }
            }
        }
        entries.push(entry);
    }
    (entries, findings)
}

/// What is wrong with a drawn type's value bindings: unknown or non-text roles, a missing role, or a name its one call never records.
fn bindings(
    place: &str,
    kind: &str,
    name: &str,
    entry: &Value,
    run: &RecordedRun,
) -> Vec<PageFinding> {
    let (_, reads) = roles(kind);
    let mut findings = Vec::new();
    let given = entry["values"].as_object();
    if entry.get("values").is_some_and(|v| !v.is_object()) {
        findings.push(PageFinding(format!(
            "{place}'s values must map roles to recorded value names"
        )));
    }
    for (role, value) in given.into_iter().flatten() {
        if !reads.iter().any(|r| r.name == role) {
            findings.push(PageFinding(format!(
                "{place} gives {kind} a role {role}, which it doesn't read"
            )));
        } else if !value.is_string() && kind == "P04" && role == "capacity" {
            findings.push(PageFinding(format!(
                "{place}'s capacity must be text: a recorded value's name, or a fixed number written as text, such as \"3\""
            )));
        } else if !value.is_string() {
            findings.push(PageFinding(format!(
                "{place}'s {role} must be text: a recorded value's name"
            )));
        }
    }
    let named = |role: &str| given.and_then(|v| v.get(role)).and_then(Value::as_str);
    let fixed = |text: &str| text.parse::<f64>().is_ok_and(f64::is_finite);
    if kind == "P04" && named("used").is_none() && named("free").is_none() {
        findings.push(PageFinding(format!(
            "{place} must name the value that holds P04's used or free units"
        )));
    }
    let names: Vec<&str> = reads
        .iter()
        .filter_map(|r| {
            let given = given.and_then(|v| v.get(r.name));
            let name = match given {
                Some(value) => value.as_str()?,
                None => r.default.filter(|_| r.needed)?,
            };
            (!(kind == "P04" && r.name == "capacity" && fixed(name))).then_some(name)
        })
        .collect();
    let Some(main) = names.first() else {
        return findings;
    };
    let function = entry["function"].as_str();
    let within = function.map_or(String::new(), |f| format!(" in {f}"));
    let Some(first) = run.steps.iter().find(|step| {
        function.is_none_or(|f| step.function == f) && step.values.contains_key(*main)
    }) else {
        findings.push(PageFinding(format!(
            "{place} reads {main}, which recording {name} never records{within}"
        )));
        return findings;
    };
    let call: Vec<&recording::Step> = run
        .steps
        .iter()
        .filter(|s| s.file == first.file && s.function == first.function && s.call == first.call)
        .collect();
    for value in &names[1..] {
        if !call.iter().any(|step| step.values.contains_key(*value)) {
            findings.push(PageFinding(format!(
                "{place} reads {value}, which recording {name} never records in the call of {} it draws",
                first.function
            )));
        }
    }
    findings
}

/// What the visualization map and the flow-map rule ask of this package that its documents don't carry.
fn manifest(
    course: &Course,
    id: &PackageId,
    asked: &[Asked],
    entries: &[Value],
    parts: &[(&'static str, String)],
) -> Vec<PageFinding> {
    let carried = |document: &str, kind: &str, topic: Option<&str>, part: Option<usize>| {
        asked.iter().zip(entries).any(|(one, entry)| {
            one.document == document
                && entry["type"].as_str() == Some(kind)
                && topic.is_none_or(|t| entry["topic"].as_str() == Some(t))
                && part.is_none_or(|p| one.part == Some(p))
        })
    };
    let topics = course.pictures(id);
    let mut findings = Vec::new();
    for (one, entry) in asked.iter().zip(entries) {
        if let Some(topic) = entry["topic"].as_str()
            && !topics.iter().any(|t| topic_number(t) == topic)
        {
            findings.push(PageFinding(format!(
                "{} names topic {topic}, which the visualization map doesn't list for {id}",
                one.place()
            )));
        }
    }
    for topic in &topics {
        let number = topic_number(topic);
        for (document, kinds) in [("theory", &topic.theory), ("practical", &topic.practical)] {
            for kind in kinds {
                if !carried(document, kind, Some(number), None) {
                    findings.push(PageFinding(format!(
                        "the {document} document lacks the {kind} visualization the visualization map names for {}, in a block naming topic {number}",
                        topic.topic
                    )));
                }
            }
        }
    }
    for (at, (document, part)) in parts.iter().enumerate() {
        if *document == "practical" && !carried(document, FLOW_MAP, None, Some(at)) {
            findings.push(PageFinding(format!(
                "the {document} document's {part} lacks its {FLOW_MAP} flow map"
            )));
        }
    }
    findings
}

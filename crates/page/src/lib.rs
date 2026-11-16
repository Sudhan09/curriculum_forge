//! Renders the reading page and checks the assembled page before anything may deliver it.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use course::{Course, PackageId};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use recording::RecordedRun;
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

/// One visualization a document asks for: its document, the Practical part it sits in and its block's text.
struct Asked {
    document: &'static str,
    part: Option<String>,
    text: String,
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

/// Markdown to HTML with raw HTML shown as text, images as their alt text and each visualization block as a figure.
fn render(
    markdown: &str,
    document: &'static str,
    asked: &mut Vec<Asked>,
    parts: &mut Vec<(&'static str, String)>,
) -> String {
    let parser = Parser::new_ext(
        markdown,
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH,
    )
    .map(|event| match event {
        Event::Html(text) | Event::InlineHtml(text) => Event::Text(text),
        other => other,
    });
    let mut events = Vec::new();
    let mut in_image = 0_u32;
    let mut block: Option<String> = None;
    let mut heading: Option<String> = None;
    let mut part: Option<String> = None;
    for event in parser {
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
                    part: part.clone(),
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
                part = (title.starts_with("Part ") && title != "Part reference notes")
                    .then(|| title.to_string());
                if let Some(name) = &part {
                    parts.push((document, name.clone()));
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
    for kind in course::DOCUMENT_KINDS {
        let text = documents.get(kind).map(String::as_str).unwrap_or_default();
        let _written = write!(
            body,
            "<section id=\"{kind}\">\n{}</section>\n",
            render(text, kind, &mut asked, &mut parts)
        );
    }
    let recorded: BTreeMap<String, RecordedRun> = runs
        .values()
        .filter_map(|bytes| RecordedRun::parse(bytes).ok())
        .map(|run| (run.entry.clone(), run))
        .collect();
    let (entries, mut findings) = visualizations(&asked, &recorded);
    if let Some(id) = id {
        findings.extend(manifest(course, id, &asked, &entries, &parts));
    }
    let named: BTreeMap<&String, &RecordedRun> = entries
        .iter()
        .filter_map(|e| e["recording"].as_str())
        .filter_map(|name| recorded.get_key_value(name))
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
    recorded: &BTreeMap<String, RecordedRun>,
) -> (Vec<Value>, Vec<PageFinding>) {
    let mut findings = Vec::new();
    let mut entries = Vec::new();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for one in asked {
        let count = counts.entry(one.document).or_default();
        *count += 1;
        let place = format!("visualization {count} in the {} document", one.document);
        let entry: Value = serde_json::from_str(&one.text).unwrap_or(Value::Null);
        let (Some(kind), Some(name)) = (entry["type"].as_str(), entry["recording"].as_str()) else {
            findings.push(PageFinding(format!(
                "{place} isn't valid: it needs JSON with a type and a recording"
            )));
            entries.push(Value::Null);
            continue;
        };
        if !DRAWN.contains(&kind) {
            findings.push(PageFinding(format!(
                "{place} is {kind}, which the page can't draw yet"
            )));
        }
        match recorded.get(name) {
            None => findings.push(PageFinding(format!(
                "{place} names recording {name}, which the package hasn't recorded"
            ))),
            Some(run) => {
                let names = entry["values"]
                    .as_object()
                    .into_iter()
                    .flat_map(|values| values.values())
                    .filter_map(Value::as_str)
                    .filter(|value| value.parse::<f64>().is_err());
                for value in names {
                    if !run.steps.iter().any(|step| step.values.contains_key(value)) {
                        findings.push(PageFinding(format!(
                            "{place} reads {value}, which recording {name} never records"
                        )));
                    }
                }
            }
        }
        entries.push(entry);
    }
    (entries, findings)
}

/// What the visualization map and the flow-map rule ask of this package that its documents don't carry.
fn manifest(
    course: &Course,
    id: &PackageId,
    asked: &[Asked],
    entries: &[Value],
    parts: &[(&'static str, String)],
) -> Vec<PageFinding> {
    let carried = |document: &str, kind: &str, part: Option<&str>| {
        asked.iter().zip(entries).any(|(one, entry)| {
            one.document == document
                && entry["type"].as_str() == Some(kind)
                && part.is_none_or(|p| one.part.as_deref() == Some(p))
        })
    };
    let mut findings = Vec::new();
    for topic in course.pictures(id) {
        for (document, kinds) in [("theory", &topic.theory), ("practical", &topic.practical)] {
            for kind in kinds {
                if !carried(document, kind, None) {
                    findings.push(PageFinding(format!(
                        "the {document} document lacks the {kind} visualization the visualization map names for {}",
                        topic.topic
                    )));
                }
            }
        }
    }
    for (document, part) in parts.iter().filter(|(d, _)| *d == "practical") {
        if !carried(document, FLOW_MAP, Some(part)) {
            findings.push(PageFinding(format!(
                "the {document} document's {part} lacks its {FLOW_MAP} flow map"
            )));
        }
    }
    findings
}

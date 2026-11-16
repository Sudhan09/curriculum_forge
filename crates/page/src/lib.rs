//! Renders the reading page and checks the assembled page before anything may deliver it.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use course::Course;
use pulldown_cmark::{Event, Options, Parser, html};
use sha2::{Digest, Sha256};

/// The built visualization script, embedded so the page loads nothing from outside.
const SCRIPT: &str = include_str!("../../../web/dist/forge-visualizations.js");

/// The page's own styles.
const STYLE: &str = "body{max-width:48rem;margin:2rem auto;padding:0 1rem;font:16px/1.6 system-ui,sans-serif}\
pre{overflow-x:auto;padding:.75rem;background:#f4f4f4}section{margin-bottom:3rem}";

/// A problem with the assembled page; it becomes a normal finding and goes through fixing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageFinding(pub String);

/// A page that passed verification; only build makes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedPage {
    bytes: Vec<u8>,
}

impl VerifiedPage {
    /// The page's HTML bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Takes the page's HTML bytes.
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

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

/// Markdown to HTML with raw HTML shown as text and images shown as their alt text.
fn render(markdown: &str) -> String {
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
    for event in parser {
        match event {
            Event::Start(pulldown_cmark::Tag::Image { .. }) => in_image += 1,
            Event::End(pulldown_cmark::TagEnd::Image) => in_image = in_image.saturating_sub(1),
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

/// Renders the three documents into one page, then verifies the assembled page.
pub fn build(
    course: &Course,
    documents: &BTreeMap<String, String>,
) -> Result<VerifiedPage, Vec<PageFinding>> {
    let mut body = String::new();
    for kind in course::DOCUMENT_KINDS {
        let text = documents.get(kind).map(String::as_str).unwrap_or_default();
        let _written = write!(
            body,
            "<section id=\"{kind}\">\n{}</section>\n",
            render(text)
        );
    }
    let page = format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
<meta http-equiv=\"Content-Security-Policy\" content=\"{}\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>{STYLE}</style>\n</head>\n\
<body>\n{body}<script>{SCRIPT}</script>\n</body>\n</html>\n",
        policy(),
        escape(&course.settings().name)
    );
    let findings = verify(&page, documents);
    if findings.is_empty() {
        Ok(VerifiedPage {
            bytes: page.into_bytes(),
        })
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
    if lower.contains("url(") || lower.contains("@import") {
        findings.push(PageFinding(
            "the page's styles load something from outside".to_string(),
        ));
    }
    let scripts = tags
        .iter()
        .filter(|tag| tag.split_whitespace().next() == Some("script"))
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

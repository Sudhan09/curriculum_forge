//! The Banned content check: no time estimates, meta lines, internal codes, dialogue, em dashes, tone-lint words or title-case headings.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use regex::{Captures, Regex};

use crate::prose::Doc;
use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "banned",
    rule: "No time estimates (outside the mock interview), meta lines, internal codes, dialogue characters or em dashes; \
           none of the course's tone-lint words, phrases or patterns in prose; and no headings in title case.",
    source: include_str!("banned.rs"),
    rule_data,
    run,
};

/// The repo's G3 patterns; the look-arounds and the range's repeated letter are checked in code after each match.
const TIME: &str = r"(?i)\b(?:about|around|roughly|approximately|approx\.|spend|spending|allow|budget|takes?|taking)\s+(?:an?\s+|half\s+an?\s+|\d+(?:\.\d+)?(?:\s*(?:-|–|to)\s*\d+(?:\.\d+)?)?\s*)(?:min|mins|minutes?|hrs?|hours?)\b|\btime[- ]box";
const META: &str = r"^[\s>*_-]*Needs:|\bUsed in:|\bYou are here\b";
const NEXT: &str = "Next:";
const DAY_REF: &str = r"(?:P\d-)?D\d{1,3}";
const ID_PATTERNS: [&str; 6] = [
    r"\bDays? \d+",
    r"\bS\d{1,2}:[A-Z0-9][\w.]*",
    r"\b\d{1,2}·[A-Z]\d+",
    r"\bS\d{1,2}-\d+\.\d+|\bP\d-S\d{1,2}-",
    r"\[Covers",
    r"\bCE\d+-D\d+",
];
const LAB_CASE: &str = r"D[1-7](?:[–-]D?[1-7])?";
const RANGE: &str = r"([A-Z])(\d{1,2})\s*[–-]\s*([A-Z])?(\d{1,2})";
const S_COUNTER: &str = r"\bS\d{1,2} \d+/\d+";
const SPEAKER: &str = r"^[\s>]*(?:[-*]\s+)?\*{0,2}([A-Z][a-z]+)\*{0,2}:\*{0,2}\s";
const EM_DASH: char = '\u{2014}';
/// The small words a title-case heading keeps lowercase, from study_master's tone lint.
const SMALL: [&str; 27] = [
    "a", "an", "the", "and", "or", "but", "nor", "for", "of", "in", "on", "at", "to", "by", "with",
    "from", "as", "vs", "via", "per", "into", "onto", "over", "than", "up", "out", "off",
];
/// The Practical round where timing is the point.
const MOCK: &str = "Round 4 - Mock interview";

struct Patterns {
    time: Regex,
    meta: Regex,
    next: Regex,
    day_ref: Regex,
    ids: Vec<Regex>,
    lab_case: Regex,
    range: Regex,
    counter: Regex,
    speaker: Regex,
    wiki: Regex,
    target: Regex,
    url: Regex,
    word: Regex,
    capital: Regex,
}

static PATTERNS: LazyLock<Option<Patterns>> = LazyLock::new(|| {
    Some(Patterns {
        time: Regex::new(TIME).ok()?,
        meta: Regex::new(META).ok()?,
        next: Regex::new(NEXT).ok()?,
        day_ref: Regex::new(DAY_REF).ok()?,
        ids: ID_PATTERNS
            .iter()
            .map(|p| Regex::new(p).ok())
            .collect::<Option<_>>()?,
        lab_case: Regex::new(LAB_CASE).ok()?,
        range: Regex::new(RANGE).ok()?,
        counter: Regex::new(S_COUNTER).ok()?,
        speaker: Regex::new(SPEAKER).ok()?,
        wiki: Regex::new(r"!?\[\[([^\]|]*)(?:\|([^\]]*))?\]\]").ok()?,
        target: Regex::new(r"\]\([^)]*\)").ok()?,
        url: Regex::new(r"https?://\S+").ok()?,
        word: Regex::new(r"[A-Za-z][\w'’-]*").ok()?,
        capital: Regex::new(r"[A-Z][\w'-]*").ok()?,
    })
});

/// The calendars the learner names depend on: this week's, and W33's, PF-1's and PF-3's when the course has them.
fn calendar_marks(inputs: &CheckInputs) -> (Option<u32>, [Option<u32>; 3]) {
    let mark = |id: &str| inputs.calendars.get(id).copied();
    (
        inputs.plan.as_ref().map(|p| p.calendar),
        [mark("W33"), mark("PF-1"), mark("PF-3")],
    )
}

fn rule_data(inputs: &CheckInputs) -> String {
    let tone: Vec<_> = inputs
        .tone_lint
        .iter()
        .map(|r| (&r.id, &r.kind, &r.patterns, &r.message))
        .collect();
    let week = inputs.plan.as_ref().map(|p| p.id.clone());
    format!(
        "{TIME} {META} {NEXT} {DAY_REF} {ID_PATTERNS:?} {LAB_CASE} {RANGE} {S_COUNTER} {SPEAKER} {SMALL:?} {MOCK} \
         {week:?} {:?} {tone:?}",
        calendar_marks(inputs)
    )
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Each match whose neighbours pass `fits`, scanning on from a failed start as a look-around would.
fn hits<'t>(
    regex: &Regex,
    text: &'t str,
    fits: impl Fn(&Captures<'t>, Option<char>, &str) -> bool,
) -> Vec<Captures<'t>> {
    let mut found = Vec::new();
    let mut at = 0;
    while at <= text.len() {
        let Some(caps) = regex.captures_at(text, at) else {
            break;
        };
        let Some(m) = caps.get(0) else {
            break;
        };
        let step = text[m.start()..].chars().next().map_or(1, char::len_utf8);
        if fits(
            &caps,
            text[..m.start()].chars().next_back(),
            &text[m.end()..],
        ) {
            at = if m.end() > m.start() {
                m.end()
            } else {
                m.start() + step
            };
            found.push(caps);
        } else {
            at = m.start() + step;
        }
    }
    found
}

/// Text without the lab cases D1 to D7, as the repo strips them.
fn without_lab_cases(p: &Patterns, text: &str) -> String {
    let cases = hits(&p.lab_case, text, |_, before, after| {
        before.is_none_or(|c| !is_word(c) && c != '-')
            && after.chars().next().is_none_or(|c| !is_word(c) && c != '.')
    });
    let mut out = String::new();
    let mut last = 0;
    for m in cases.iter().filter_map(|c| c.get(0)) {
        out.push_str(&text[last..m.start()]);
        last = m.end();
    }
    out.push_str(&text[last..]);
    out
}

/// The internal codes in one line, as the repo's G3 finds them.
fn id_problems(p: &Patterns, line: &str, inputs: &CheckInputs) -> Vec<String> {
    let (calendar, [w33, pf1, pf3]) = calendar_marks(inputs);
    let week = inputs.plan.as_ref().map_or("", |plan| plan.id.as_str());
    let program = week.starts_with("PF") || week.starts_with("PR");
    let past = |mark: Option<u32>| calendar.zip(mark).is_some_and(|(c, m)| c > m);
    let reached = |mark: Option<u32>| calendar.zip(mark).is_some_and(|(c, m)| c >= m);
    let text = if past(pf3) {
        without_lab_cases(p, line)
    } else {
        line.to_string()
    };
    let scanned = if program {
        without_lab_cases(p, &text)
    } else {
        text.clone()
    };
    let mut found: Vec<String> = hits(&p.day_ref, &scanned, |_, before, after| {
        before.is_none_or(|c| !is_word(c) && c != '-')
            && !after.starts_with(is_word)
            && !(after.starts_with('.') && after[1..].starts_with(|c: char| c.is_ascii_digit()))
    })
    .iter()
    .filter_map(|c| c.get(0))
    .map(|m| m.as_str().to_string())
    .filter(|h| !text.contains(&format!("`{h}`")))
    .collect();
    for id in &p.ids {
        found.extend(id.find_iter(&scanned).map(|m| m.as_str().to_string()));
    }
    let ranges = hits(&p.range, &text, |caps, before, after| {
        before.is_none_or(|c| !is_word(c) && !"·:/#-".contains(c))
            && caps
                .get(3)
                .is_none_or(|l| Some(l.as_str()) == caps.get(1).map(|f| f.as_str()))
            && !after.starts_with(|c: char| is_word(c) || c == '.')
    });
    for caps in ranges {
        let letter = caps.get(1).map_or("", |m| m.as_str());
        let number = |k| {
            caps.get(k)
                .and_then(|m| m.as_str().parse::<u32>().ok())
                .unwrap_or(0)
        };
        let (lo, hi) = (number(2).min(number(4)), number(2).max(number(4)));
        let allowed = matches!(letter, "W" | "P")
            || (letter == "A" && hi <= 4)
            || (letter == "G" && lo >= 1 && hi <= 6)
            || (matches!(letter, "H" | "J") && reached(w33))
            || (matches!(letter, "L" | "N") && reached(pf1))
            || (letter == "D" && hi <= 7 && (program || past(pf3)));
        if !allowed {
            found.extend(caps.get(0).map(|m| m.as_str().to_string()));
        }
    }
    found.extend(p.counter.find_iter(&text).map(|m| m.as_str().to_string()));
    found
}

/// A line as a reader reads its prose: no code spans, link targets or web addresses.
fn prose_text(p: &Patterns, line: &str) -> String {
    let no_code: String = line.split('`').step_by(2).collect::<Vec<_>>().join(" ");
    let no_wiki = p.wiki.replace_all(&no_code, |c: &Captures<'_>| {
        c.get(2)
            .map_or(String::new(), |alias| alias.as_str().to_string())
    });
    let no_target = p.target.replace_all(&no_wiki, "]");
    p.url.replace_all(&no_target, "").into_owned()
}

/// Words the package's prose capitalizes mid-sentence: names, which a heading may capitalize.
fn known_names(p: &Patterns, docs: &[Doc<'_>]) -> BTreeSet<String> {
    let mut known = BTreeSet::new();
    for doc in docs {
        let heads: BTreeSet<usize> = doc.heads.iter().map(|(at, _, _)| *at).collect();
        for (n, line) in doc.lines.iter().enumerate() {
            if doc.in_code(n) || heads.contains(&n) {
                continue;
            }
            let text = prose_text(p, line);
            for m in p.capital.find_iter(&text) {
                let mut before = text[..m.start()].chars().rev();
                let spaced = before.next() == Some(' ');
                if spaced
                    && before
                        .next()
                        .is_some_and(|c| c.is_ascii_lowercase() || ",;".contains(c))
                {
                    known.insert(m.as_str().to_string());
                }
            }
        }
    }
    known
}

/// Whether a heading is in title case: a part of it, split at a dash or colon, capitalizes two plain words after its first.
fn title_case(p: &Patterns, title: &str, known: &BTreeSet<String>) -> bool {
    let title: String = title.split('`').step_by(2).collect::<Vec<_>>().join(" ");
    title
        .split([':', '–'])
        .flat_map(|part| part.split(" - "))
        .any(|part| {
            let words: Vec<&str> = p.word.find_iter(part).map(|m| m.as_str()).skip(1).collect();
            let major: Vec<&str> = words
                .into_iter()
                .filter(|w| !SMALL.contains(&w.to_lowercase().as_str()))
                .collect();
            if major.iter().any(|w| w.starts_with(char::is_lowercase)) {
                return false;
            }
            let plain = major.iter().filter(|w| {
                let rest = &w[1..];
                w.len() > 1
                    && w.starts_with(char::is_uppercase)
                    && rest.chars().any(char::is_lowercase)
                    && !rest.chars().any(char::is_uppercase)
                    && !known.contains(**w)
            });
            plain.count() >= 2
        })
}

/// One document's problems, each with its line index.
fn document_problems(
    p: &Patterns,
    doc: &Doc<'_>,
    inputs: &CheckInputs,
    tone: &[(&course::ToneRule, Vec<ToneRegex>)],
    known: &BTreeSet<String>,
) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    let skip = |n: usize| {
        doc.blocks
            .iter()
            .any(|b| !matches!(b.info, "markdown" | "md") && b.contains(n))
    };
    let mock = doc
        .heads
        .iter()
        .find(|(_, _, title)| *title == MOCK)
        .map(|(at, level, _)| {
            let end = doc
                .heads
                .iter()
                .find(|(j, lv, _)| j > at && lv <= level)
                .map_or(doc.lines.len(), |(j, _, _)| *j);
            (*at, end)
        });
    let heads: BTreeSet<usize> = doc.heads.iter().map(|(at, _, _)| *at).collect();
    let mut labels: Vec<String> = Vec::new();
    for (n, line) in doc.lines.iter().enumerate() {
        if skip(n) {
            continue;
        }
        let at = n + 1;
        if !mock.is_some_and(|(first, end)| (first..end).contains(&n)) {
            for m in p.time.find_iter(line) {
                found.push((n, format!("line {at}: time estimate '{}'", m.as_str())));
            }
        }
        let next = hits(&p.next, line, |_, before, after| {
            before.is_none_or(|c| c != '*' && !is_word(c)) && !after.starts_with('*')
        });
        for m in p
            .meta
            .find_iter(line)
            .chain(next.iter().filter_map(|c| c.get(0)))
        {
            let shown = m.as_str().trim_matches([' ', '>', '*', '_', '-']);
            found.push((n, format!("line {at}: meta line '{shown}'")));
        }
        for code in id_problems(p, line, inputs) {
            found.push((n, format!("line {at}: internal code '{code}'")));
        }
        if let Some(name) = p.speaker.captures(line).and_then(|c| c.get(1)) {
            labels.push(name.as_str().to_string());
        } else if !line.trim().is_empty() {
            labels.clear();
        }
        if let [.., first, second, third] = labels.as_slice()
            && first == third
            && first != second
        {
            found.push((
                n,
                format!("line {at}: dialogue characters ({second}, {third})"),
            ));
            labels.clear();
        }
        let spoken: String = line.split('`').step_by(2).collect::<Vec<_>>().join(" ");
        if spoken.contains(EM_DASH) {
            found.push((n, format!("line {at}: an em dash")));
        }
        if heads.contains(&n) || doc.in_code(n) {
            continue;
        }
        let text = prose_text(p, line);
        for (rule, regexes) in tone {
            for (loose, bounded) in regexes {
                for word in tone_matches(&text, loose, bounded.as_ref()) {
                    found.push((
                        n,
                        format!("line {at}: '{word}' ({}: {})", rule.id, rule.message),
                    ));
                }
            }
        }
    }
    for (at, _, title) in &doc.heads {
        if title_case(p, title, known) {
            found.push((
                *at,
                format!("line {}: a title-case heading ('{title}')", at + 1),
            ));
        }
    }
    found
}

/// One tone pattern: as it matches anywhere, and for words and phrases, anchored with a word boundary after it.
type ToneRegex = (Regex, Option<Regex>);

/// A tone rule's patterns: words and phrases ignore case and match whole, a regex is used as written.
fn tone_regexes(rule: &course::ToneRule) -> Option<Vec<ToneRegex>> {
    rule.patterns
        .iter()
        .map(|p| match rule.kind.as_str() {
            "regex" => Some((Regex::new(p).ok()?, None)),
            _ => Some((
                Regex::new(&format!("(?i)(?:{p})")).ok()?,
                Some(Regex::new(&format!(r"(?i)^(?:{p})\b")).ok()?),
            )),
        })
        .collect()
}

/// Whether text[start..end] is a whole word or phrase: no word character glued to an edge that is itself one.
fn whole_word(text: &str, start: usize, end: usize) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let glued_before = text[start..].chars().next().is_some_and(word)
        && text[..start].chars().next_back().is_some_and(word);
    let glued_after = text[..end].chars().next_back().is_some_and(word)
        && text[end..].chars().next().is_some_and(word);
    !glued_before && !glued_after
}

/// Every match of a tone pattern in a line; for words and phrases, a match glued to a word is tried again from its
/// start with a word boundary after it, so a longer form still matches.
fn tone_matches<'t>(text: &'t str, loose: &Regex, bounded: Option<&Regex>) -> Vec<&'t str> {
    let Some(bounded) = bounded else {
        return loose.find_iter(text).map(|m| m.as_str()).collect();
    };
    let mut found = Vec::new();
    let mut pos = 0;
    while let Some(m) = loose.find_at(text, pos) {
        let next = m.start() + text[m.start()..].chars().next().map_or(1, char::len_utf8);
        let end = if whole_word(text, m.start(), m.end()) {
            Some(m.end())
        } else {
            bounded
                .find(&text[m.start()..])
                .map(|b| m.start() + b.end())
                .filter(|end| whole_word(text, m.start(), *end))
        };
        match end {
            Some(end) if end > m.start() => {
                found.push(&text[m.start()..end]);
                pos = end;
            }
            _ => pos = next,
        }
        if pos >= text.len() {
            break;
        }
    }
    found
}

fn run(inputs: &CheckInputs) -> Vec<CheckFinding> {
    let Some(p) = PATTERNS.as_ref() else {
        return Vec::new();
    };
    let tone: Vec<(&course::ToneRule, Vec<ToneRegex>)> = inputs
        .tone_lint
        .iter()
        .filter(|r| !r.patterns.iter().all(|pat| pat == &EM_DASH.to_string()))
        .filter_map(|r| tone_regexes(r).map(|regexes| (r, regexes)))
        .collect();
    let texts: Vec<(&str, String)> = ["theory", "practical", "answers"]
        .into_iter()
        .filter_map(|kind| inputs.document(kind).map(|text| (kind, text)))
        .collect();
    let docs: Vec<Doc<'_>> = texts.iter().map(|(_, text)| Doc::read(text)).collect();
    let known = known_names(p, &docs);
    let mut problems: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for ((kind, _), doc) in texts.iter().zip(&docs) {
        for (n, problem) in document_problems(p, doc, inputs, &tone, &known) {
            problems
                .entry(((*kind).to_string(), doc.section_of(n)))
                .or_default()
                .push(problem);
        }
    }
    problems
        .into_iter()
        .map(|((document, section), list)| CheckFinding {
            document,
            section,
            what: format!("Banned content: {}", list.join("; ")),
            fix: "Remove each listed item: say no times, codes or meta lines, write no dialogue, end the sentence \
                  instead of an em dash, follow each tone rule's message and write headings in sentence case"
                .to_string(),
        })
        .collect()
}

//! The leak scan: a proof week's accepted text never reaches one of its jobs.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::Value;

use crate::staging::LeakScan;
use crate::{AgentError, AgentRequest, io_error};

/// The fewest words an accepted sentence has.
const LEAST_WORDS: usize = 10;
/// The documents that hold a week's accepted text.
const KINDS: [&str; 4] = ["theory", "practical", "answers", "capstone"];
/// Fence tags whose lines are text, joined like prose; any other tag marks code, read a line at a time.
const TEXT_FENCES: [&str; 9] = [
    "",
    "text",
    "txt",
    "plaintext",
    "markdown",
    "md",
    "console",
    "output",
    "picture",
];

/// Text forge already holds; an accepted sentence found here is shared, so it is no leak.
#[derive(Clone, Debug)]
pub struct KnownSource {
    /// The week whose prior work this is, or None for text every week shares.
    pub week: Option<String>,
    pub root: PathBuf,
}

/// Who holds a sentence: one week alone, or more than one source.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    Week(usize),
    Shared,
}

/// Every accepted week's sentences, and who else holds each one.
struct Index {
    weeks: Vec<String>,
    docs: BTreeMap<usize, HashSet<u64>>,
    owners: HashMap<u64, Owner>,
}

impl Index {
    fn week(&mut self, name: &str) -> usize {
        let name = name.to_uppercase();
        if let Some(at) = self.weeks.iter().position(|w| *w == name) {
            return at;
        }
        self.weeks.push(name);
        self.weeks.len() - 1
    }

    fn claim(&mut self, sentence: u64, owner: Owner) {
        match self.owners.entry(sentence) {
            Entry::Vacant(slot) => {
                slot.insert(owner);
            }
            Entry::Occupied(mut slot) => {
                if *slot.get() != owner {
                    slot.insert(Owner::Shared);
                }
            }
        }
    }
}

/// Settings for a proof course's scan, with its index built on first use.
struct Proof {
    private_dir: Option<PathBuf>,
    known: Vec<KnownSource>,
    index: Mutex<Option<Arc<Index>>>,
}

/// Keeps a proof week's accepted text out of its jobs; other courses have none to keep out.
pub struct LeakGuard {
    proof: Option<Proof>,
}

/// How many of a piece's words are prose: a word joined to others by a code mark, as in `retry_if_exception`, is a code name.
fn prose_words(piece: &str) -> usize {
    piece
        .replace("\\'", "'")
        .replace("\\\"", "\"")
        .split_whitespace()
        .map(|token| token.trim_matches(|c: char| c.is_ascii_punctuation()))
        .filter(|token| {
            token
                .chars()
                .all(|c| c.is_alphanumeric() || c == '\'' || c == '-' || !c.is_ascii())
        })
        .map(|token| {
            token
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|word| !word.is_empty())
                .count()
        })
        .sum()
}

/// The fence a line leaves open: its mark, the mark's length, and whether it holds code.
fn fenced(open: Option<(char, usize, bool)>, body: &str) -> Option<(char, usize, bool)> {
    let mark = body.chars().next()?;
    let run = body.chars().take_while(|c| *c == mark).count();
    match open {
        Some((m, n, _)) if m == mark && run >= n && body[run..].trim().is_empty() => None,
        Some(open) => Some(open),
        None => {
            let tag = body[run..]
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_lowercase();
            Some((mark, run, !TEXT_FENCES.contains(&tag.as_str())))
        }
    }
}

/// Calls `found` with the hash of each sentence of at least ten prose words, lower case without punctuation, per line
/// and per Markdown block with its line breaks joined, so rewrapping hides nothing; a code fence's lines stay apart.
fn sentences(text: &str, found: &mut dyn FnMut(u64)) {
    let mut part = |piece: &str| {
        if prose_words(piece) < LEAST_WORDS {
            return;
        }
        let plain: String = piece
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    ' '
                }
            })
            .collect();
        let words: Vec<&str> = plain
            .split_whitespace()
            .skip_while(|w| w.chars().all(|c| c.is_ascii_digit()))
            .collect();
        if words.len() >= LEAST_WORDS {
            let mut hasher = DefaultHasher::new();
            words.hash(&mut hasher);
            found(hasher.finish());
        }
    };
    let mut split = |line: &str| {
        let mut start = 0;
        let mut chars = line.char_indices().peekable();
        while let Some((at, c)) = chars.next() {
            let ends = matches!(c, '.' | '!' | '?')
                && chars.peek().is_some_and(|(_, next)| next.is_whitespace());
            if ends {
                part(&line[start..=at]);
                start = at + 1;
            }
        }
        part(&line[start..]);
    };
    let mut paragraph: Vec<&str> = Vec::new();
    let mut fence = None;
    let flush = |paragraph: &mut Vec<&str>, split: &mut dyn FnMut(&str)| {
        if paragraph.len() > 1 {
            split(&paragraph.join(" "));
        }
        paragraph.clear();
    };
    for line in text.lines().chain([""]) {
        split(line);
        let mut body = line.trim();
        while let Some(rest) = body.strip_prefix('>') {
            body = rest.trim_start();
        }
        if body.starts_with("```") || body.starts_with("~~~") {
            flush(&mut paragraph, &mut split);
            fence = fenced(fence, body);
            continue;
        }
        if fence.is_some_and(|(_, _, code)| code) {
            continue;
        }
        let list_item = body.starts_with("- ")
            || body.starts_with("* ")
            || body.starts_with("+ ")
            || body
                .split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
        if body.is_empty() || body.starts_with('#') || body.starts_with('|') {
            flush(&mut paragraph, &mut split);
        } else {
            if list_item {
                flush(&mut paragraph, &mut split);
            }
            paragraph.push(body);
        }
    }
}

/// Calls `found` for each sentence of a file, and of its text values when it is JSON.
fn file_sentences(name: &str, bytes: &[u8], found: &mut dyn FnMut(u64)) {
    let text = String::from_utf8_lossy(bytes);
    sentences(&text, found);
    if name.ends_with(".json")
        && let Ok(value) = serde_json::from_str::<Value>(&text)
    {
        let mut stack = vec![&value];
        while let Some(value) = stack.pop() {
            match value {
                Value::String(s) => sentences(s, found),
                Value::Array(items) => stack.extend(items),
                Value::Object(fields) => stack.extend(fields.values()),
                _ => {}
            }
        }
    }
}

/// Every file under a folder, or the file itself.
fn files_under(root: &Path) -> Result<Vec<PathBuf>, AgentError> {
    let mut found = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(path) = stack.pop() {
        if path.is_dir() {
            for entry in fs::read_dir(&path).map_err(|e| io_error(&path, e))? {
                stack.push(entry.map_err(|e| io_error(&path, e))?.path());
            }
        } else if path.is_file() {
            found.push(path);
        }
    }
    Ok(found)
}

/// The accepted documents in one week's folder of the private folder.
fn accepted_documents(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut documents: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.file_name().is_some_and(|n| {
                    let n = n.to_string_lossy();
                    KINDS.iter().any(|k| n.ends_with(&format!("_{k}.md")))
                })
        })
        .collect();
    documents.sort();
    documents
}

fn missing(path: &str) -> AgentError {
    AgentError::PrivateCorpusMissing {
        path: PathBuf::from(path),
    }
}

impl Proof {
    fn build(&self, accepted: &Path) -> Result<Index, AgentError> {
        let mut index = Index {
            weeks: Vec::new(),
            docs: BTreeMap::new(),
            owners: HashMap::new(),
        };
        let folders = fs::read_dir(accepted).map_err(|_| missing("accepted"))?;
        for folder in folders.flatten().filter(|e| e.path().is_dir()) {
            let week = index.week(&folder.file_name().to_string_lossy());
            for document in accepted_documents(&folder.path()) {
                let bytes = fs::read(&document).map_err(|_| missing("accepted"))?;
                let mut found = Vec::new();
                file_sentences("", &bytes, &mut |h| found.push(h));
                for sentence in found {
                    index.claim(sentence, Owner::Week(week));
                    index.docs.entry(week).or_default().insert(sentence);
                }
            }
        }
        for source in &self.known {
            let owner = match &source.week {
                Some(week) => Owner::Week(index.week(week)),
                None => Owner::Shared,
            };
            for file in files_under(&source.root)? {
                let bytes = fs::read(&file).map_err(|e| io_error(&file, e))?;
                let name = file.to_string_lossy().to_string();
                let mut found = Vec::new();
                file_sentences(&name, &bytes, &mut |h| found.push(h));
                for sentence in found {
                    index.claim(sentence, owner);
                }
            }
        }
        Ok(index)
    }

    fn index(&self, accepted: &Path) -> Result<Arc<Index>, AgentError> {
        let mut cached = self
            .index
            .lock()
            .map_err(|_| io_error(accepted, "the leak index lock was poisoned"))?;
        if let Some(index) = cached.as_ref() {
            return Ok(Arc::clone(index));
        }
        let index = Arc::new(self.build(accepted)?);
        *cached = Some(Arc::clone(&index));
        Ok(index)
    }
}

impl LeakGuard {
    /// No scan, for a course with no accepted weeks.
    pub fn off() -> LeakGuard {
        LeakGuard { proof: None }
    }

    /// The scan for a proof course: its private folder, if set, and the text forge already holds.
    pub fn proof(private_dir: Option<PathBuf>, known: Vec<KnownSource>) -> LeakGuard {
        LeakGuard {
            proof: Some(Proof {
                private_dir,
                known,
                index: Mutex::new(None),
            }),
        }
    }

    /// Searches the job's inputs and brief for the target week's own accepted sentences; a proof course gets its record.
    pub(crate) fn check(
        &self,
        request: &AgentRequest,
        brief: &str,
        job_id: &str,
    ) -> Result<Option<LeakScan>, AgentError> {
        let Some(proof) = &self.proof else {
            return Ok(None);
        };
        let private_dir = proof
            .private_dir
            .as_ref()
            .ok_or_else(|| missing("FORGE_PRIVATE_DIR"))?;
        let folder = request.package.to_lowercase();
        let accepted = private_dir.join("accepted");
        if accepted_documents(&accepted.join(&folder)).is_empty() {
            return Err(missing(&format!("accepted/{folder}")));
        }
        let index = proof.index(&accepted)?;
        let week = index
            .weeks
            .iter()
            .position(|w| *w == request.package.to_uppercase())
            .ok_or_else(|| missing(&format!("accepted/{folder}")))?;
        let own: HashSet<u64> = index
            .docs
            .get(&week)
            .map(|docs| {
                docs.iter()
                    .copied()
                    .filter(|h| index.owners.get(h) == Some(&Owner::Week(week)))
                    .collect()
            })
            .unwrap_or_default();
        let brief = ("brief".to_string(), brief.as_bytes().to_vec());
        for (name, bytes) in request.inputs.iter().chain([(&brief.0, &brief.1)]) {
            let mut leaked = false;
            file_sentences(name, bytes, &mut |h| leaked |= own.contains(&h));
            if leaked {
                tracing::error!(
                    event = "leak_found",
                    package = %request.package,
                    step = request.step,
                    session = job_id,
                    input = %name,
                );
                return Err(AgentError::LeakFound {
                    job_id: job_id.to_string(),
                    input: name.clone(),
                });
            }
        }
        tracing::info!(
            event = "leak_scan_passed",
            package = %request.package,
            step = request.step,
            session = job_id,
            inputs = request.inputs.len(),
            sentences = own.len(),
        );
        Ok(Some(LeakScan {
            week: request.package.to_uppercase(),
            sentences: own.len(),
        }))
    }
}

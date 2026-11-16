//! Imports the proof weeks' prior work: each accepted week's documents, reference code and contracts, and the taught-term index.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use course::Course;
use serde_json::json;

use crate::import::ImportError;

/// The documents an accepted week may hold; a capstone week has a guide instead of a Theory and a Practical.
const KINDS: [&str; 4] = ["theory", "practical", "answers", "capstone"];
/// Reference files kept: source, SQL, config and notes, never environments or data.
const SOURCE: [&str; 12] = [
    "py", "pyi", "sql", "toml", "yaml", "yml", "sh", "cfg", "ini", "md", "json", "txt",
];
/// Folders that hold environments, caches or build output.
const SKIPPED: [&str; 8] = [
    "venv",
    "__pycache__",
    "target",
    "node_modules",
    "logs",
    "dbt_packages",
    "site-packages",
    "dist",
];
/// The largest reference file kept.
const MOST_BYTES: u64 = 256 * 1024;

fn fail(path: &Path, why: impl std::fmt::Display) -> ImportError {
    ImportError(format!("{}: {why}", path.display()))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), ImportError> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| fail(folder, e))?;
    }
    fs::write(path, bytes).map_err(|e| fail(path, e))
}

/// Copies a reference folder's source files, leaving environments, caches, data and big files out.
fn copy_source(from: &Path, to: &Path) -> Result<usize, ImportError> {
    let mut copied = 0;
    for entry in fs::read_dir(from).map_err(|e| fail(from, e))? {
        let entry = entry.map_err(|e| fail(from, e))?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let linked = entry.file_type().map_or(true, |t| t.is_symlink());
        if name.starts_with('.') || linked {
            continue;
        }
        if path.is_dir() {
            if !SKIPPED.contains(&name.as_str()) {
                copied += copy_source(&path, &to.join(&name))?;
            }
            continue;
        }
        let kept = path
            .extension()
            .is_some_and(|e| SOURCE.contains(&e.to_string_lossy().as_ref()));
        let size = entry.metadata().map(|m| m.len()).unwrap_or(u64::MAX);
        if kept && size <= MOST_BYTES {
            let bytes = fs::read(&path).map_err(|e| fail(&path, e))?;
            write(&to.join(&name), &bytes)?;
            copied += 1;
        }
    }
    Ok(copied)
}

/// Whether a word is an identifier: a letter or underscore, then letters, digits or underscores.
fn identifier(word: &str) -> bool {
    let mut chars = word.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Whether a token names something technical, as the repo's index reads it: a dotted name, a call, camelCase,
/// CamelCase, snake_case or SNAKE_CAPS.
fn technical(token: &str) -> bool {
    let bare = token.strip_suffix("()").unwrap_or(token);
    let parts: Vec<&str> = bare.split('.').collect();
    if !parts.iter().all(|p| identifier(p)) {
        return false;
    }
    if token.ends_with("()") || parts.len() > 1 {
        return true;
    }
    let lower_run = bare.chars().take_while(char::is_ascii_lowercase).count();
    let after = |n: usize| bare.chars().nth(n);
    let camel_lower = lower_run > 0 && after(lower_run).is_some_and(|c| c.is_ascii_uppercase());
    let upper_then_lower = bare.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && bare
            .chars()
            .skip(1)
            .take_while(char::is_ascii_lowercase)
            .count()
            > 0;
    let inner = 1 + bare
        .chars()
        .skip(1)
        .take_while(char::is_ascii_lowercase)
        .count();
    let camel = upper_then_lower
        && after(inner).is_some_and(|c| c.is_ascii_uppercase())
        && bare.len() > inner + 1;
    let snake = bare.contains('_')
        && bare.chars().all(|c| c.is_ascii_lowercase() || c == '_')
        && !bare.starts_with('_')
        && !bare.ends_with('_');
    let caps = bare.contains('_')
        && bare.chars().all(|c| c.is_ascii_uppercase() || c == '_')
        && bare.chars().take_while(char::is_ascii_uppercase).count() >= 2;
    camel_lower || camel || snake || caps
}

/// The terms a taught concept names: its code spans and its technical names.
pub fn terms(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut push = |term: &str| {
        let term = term.trim();
        if !term.is_empty() && !found.iter().any(|t| t == term) {
            found.push(term.to_string());
        }
    };
    for (i, span) in text.split('`').enumerate() {
        if i % 2 == 1 && (2..=60).contains(&span.chars().count()) && !span.contains('\n') {
            push(span);
        }
    }
    let outside: String = text
        .split('`')
        .enumerate()
        .filter(|(i, _)| i % 2 == 0)
        .map(|(_, s)| s)
        .collect::<Vec<_>>()
        .join(" ");
    for raw in outside.split(|c: char| !(c.is_ascii_alphanumeric() || "_.()".contains(c))) {
        let core = raw.trim_start_matches('(');
        let token = match core.find("()") {
            Some(at) if core[at + 2..].chars().all(|c| c == ')' || c == '.') => {
                format!("{}()", &core[..at])
            }
            _ => core
                .trim_matches(|c| c == '.' || c == '(' || c == ')')
                .to_string(),
        };
        if technical(&token) {
            push(&token);
        }
    }
    found
}

/// The taught-term index: each term credited to the earliest week whose taught concepts name it.
fn term_index(course: &Course) -> Vec<serde_json::Value> {
    let mut first: BTreeMap<String, String> = BTreeMap::new();
    let mut ordered = Vec::new();
    for entry in course.curriculum() {
        let Ok(id) = course::PackageId::parse(course, &entry.id) else {
            continue;
        };
        let Some(plan) = course.week_plan(&id) else {
            continue;
        };
        let capstone_days: Vec<&str> = plan
            .days
            .iter()
            .filter(|d| d.shape.as_deref() == Some("capstone"))
            .map(|d| d.day.as_str())
            .collect();
        for concept in plan
            .concepts
            .iter()
            .filter(|c| c.status == "taught" && !capstone_days.contains(&c.day.as_str()))
        {
            for term in terms(&concept.text) {
                if !first.contains_key(&term) {
                    first.insert(term.clone(), entry.id.clone());
                    ordered.push(json!({"term": term, "week": entry.id}));
                }
            }
        }
    }
    ordered
}

/// The curriculum id an accepted package folder holds: w03 is W03, pf-1 is PF-1.
fn week_id(folder: &str) -> String {
    folder.to_uppercase()
}

/// The name an accepted folder's documents start with: w03 holds week03_theory.md, pf-1 holds pf-1_theory.md.
fn document_stem(folder: &str) -> String {
    match folder.strip_prefix('w') {
        Some(digits) if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) => {
            format!("week{digits}")
        }
        _ => folder.to_string(),
    }
}

/// The accepted documents in a week's folder, by kind; a document named for another week stops the import.
fn documents(folder: &Path, name: &str) -> Result<BTreeMap<String, String>, ImportError> {
    let stem = document_stem(name);
    let mut found = BTreeMap::new();
    for file in fs::read_dir(folder).map_err(|e| fail(folder, e))?.flatten() {
        let file_name = file.file_name().to_string_lossy().to_string();
        let Some(kind) = KINDS
            .into_iter()
            .find(|kind| file_name.ends_with(&format!("_{kind}.md")))
        else {
            continue;
        };
        let path = file.path();
        if file_name != format!("{stem}_{kind}.md") {
            return Err(fail(&path, format!("is not named for its week, {stem}")));
        }
        if !file.file_type().is_ok_and(|t| t.is_file()) {
            return Err(fail(&path, "an accepted document must be a plain file"));
        }
        let bytes = fs::read(&path).map_err(|e| fail(&path, e))?;
        let text = String::from_utf8(bytes).map_err(|_| fail(&path, "is not UTF-8 text"))?;
        found.insert(kind.to_string(), text);
    }
    Ok(found)
}

/// Every plain file under a folder, by its path inside it; None when a link or an unreadable entry is found.
fn tree(folder: &Path) -> Option<BTreeMap<String, Vec<u8>>> {
    if fs::symlink_metadata(folder).ok()?.is_symlink() {
        return None;
    }
    let mut out = BTreeMap::new();
    let mut stack = vec![folder.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).ok()? {
            let entry = entry.ok()?;
            let (path, kind) = (entry.path(), entry.file_type().ok()?);
            if kind.is_dir() {
                stack.push(path);
            } else if kind.is_file() {
                let relative = path
                    .strip_prefix(folder)
                    .ok()?
                    .to_string_lossy()
                    .to_string();
                out.insert(relative, fs::read(&path).ok()?);
            } else {
                return None;
            }
        }
    }
    Some(out)
}

/// Imports every accepted week's prior work into the course's design/prior, replacing what was there.
pub fn import_prior(
    packages: &Path,
    references: &Path,
    course_dir: &Path,
) -> Result<usize, ImportError> {
    let live = course_dir.join("design/prior");
    let old = course_dir.join(".prior-old");
    crate::import::recover(&live, &old)?;
    let course = Course::open(course_dir).map_err(|e| ImportError(e.to_string()))?;
    let ids: Vec<String> = course.curriculum().iter().map(|e| e.id.clone()).collect();
    let staging = course_dir.join(".prior-new");
    let _cleared = fs::remove_dir_all(&staging);
    let mut weeks = 0;
    let mut seen = std::collections::BTreeSet::new();
    let mut folders: Vec<_> = fs::read_dir(packages)
        .map_err(|e| fail(packages, e))?
        .flatten()
        .filter(|e| e.path().is_dir())
        .collect();
    folders.sort_by_key(fs::DirEntry::file_name);
    for folder in &folders {
        let id = week_id(&folder.file_name().to_string_lossy());
        if ids.contains(&id) && !seen.insert(id.clone()) {
            return Err(fail(&folder.path(), format!("is a second folder for {id}")));
        }
    }
    for folder in folders {
        let name = folder.file_name().to_string_lossy().to_string();
        let id = week_id(&name);
        if !ids.contains(&id) {
            continue;
        }
        let week = staging.join(&id);
        let found = documents(&folder.path(), &name)?;
        if found.is_empty() {
            continue;
        }
        for (kind, text) in &found {
            write(&week.join(format!("{kind}.md")), text.as_bytes())?;
        }
        let reference = references.join(&name);
        if reference.is_dir() {
            copy_source(&reference, &week.join("code"))?;
        }
        let plan = course::PackageId::parse(&course, &id)
            .ok()
            .and_then(|p| course.week_plan(&p).cloned());
        let contracts = plan.map(|p| p.contracts).unwrap_or_default();
        let text = serde_json::to_string_pretty(&json!({"schema": 1, "contracts": contracts}))
            .unwrap_or_default();
        write(&week.join("contracts.json"), text.as_bytes())?;
        weeks += 1;
    }
    let index = serde_json::to_string_pretty(&json!({"schema": 1, "terms": term_index(&course)}))
        .unwrap_or_default();
    write(&staging.join("topics.json"), index.as_bytes())?;
    let unchanged = tree(&staging).is_some_and(|staged| tree(&live) == Some(staged));
    if unchanged {
        fs::remove_dir_all(&staging).map_err(|e| fail(&staging, e))?;
        return Ok(weeks);
    }
    crate::import::swap(&staging, &live, &old)?;
    Course::open(course_dir).map_err(|e| ImportError(e.to_string()))?;
    Ok(weeks)
}

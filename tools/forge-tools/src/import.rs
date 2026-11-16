//! Imports a course from the repo engine's weekly folder: plans, templates, tone rules, pictures and the lab spec.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The tone lint, copied once from the owner's unslop rules.
const TONE_LINT: &str = include_str!("../data/tone-lint.json");
/// The AI Engineering lab: Python, Postgres and llama.cpp, every image pinned.
const LAB: &str = include_str!("../data/lab.json");
/// The record of the sources the design folder was made from.
const IMPORT: &str = "import.json";

/// Why an import stopped; nothing in the course changed.
#[derive(Debug)]
pub struct ImportError(pub String);

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for ImportError {}

fn fail(path: &Path, why: impl fmt::Display) -> ImportError {
    ImportError(format!("{}: {why}", path.display()))
}

fn read(path: &Path) -> Result<String, ImportError> {
    fs::read_to_string(path).map_err(|e| fail(path, e))
}

fn write(path: &Path, text: &str) -> Result<(), ImportError> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| fail(folder, e))?;
    }
    fs::write(path, text).map_err(|e| fail(path, e))
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default() + "\n"
}

/// Where study_master's templates and picture table sit among the sources.
const STUDY_MASTER: &str = "templates/study_master";

/// Every source the import reads, by its path inside the weekly folder, with its text.
struct Sources(BTreeMap<String, String>);

impl Sources {
    fn read(weekly: &Path, study_master: &Path) -> Result<Sources, ImportError> {
        let mut found = BTreeMap::new();
        for name in ["theory-template.md", "practical-template.md", "pictures.md"] {
            let text = read(&study_master.join(name))?;
            found.insert(format!("{STUDY_MASTER}/{name}"), text);
        }
        for name in [
            "templates/practical_template.md",
            "prompts/writer_rules.md",
            "pictures/map.md",
        ] {
            found.insert(name.to_string(), read(&weekly.join(name))?);
        }
        let plans = weekly.join("state/plans");
        let entries = fs::read_dir(&plans).map_err(|e| fail(&plans, e))?;
        for entry in entries {
            let path = entry.map_err(|e| fail(&plans, e))?.path();
            if path.extension().is_some_and(|e| e == "json") {
                let name = path.file_name().map(|n| n.to_string_lossy().to_string());
                if let Some(name) = name {
                    found.insert(format!("state/plans/{name}"), read(&path)?);
                }
            }
        }
        Ok(Sources(found))
    }

    fn get(&self, name: &str) -> &str {
        self.0.get(name).map(String::as_str).unwrap_or_default()
    }

    /// One hash over every source and the tool's own data, so unchanged sources change nothing.
    fn hash(&self) -> String {
        let mut all = String::new();
        for (name, text) in &self.0 {
            all.push_str(name);
            all.push('\n');
            all.push_str(files::FileHash::of(text.as_bytes()).as_str());
            all.push('\n');
        }
        all.push_str(TONE_LINT);
        all.push_str(LAB);
        files::FileHash::of(all.as_bytes()).as_str().to_string()
    }
}

/// The section of a Markdown file under a level-2 heading, up to the next one.
fn section(text: &str, heading: &str) -> String {
    let mut lines = text.lines().skip_while(|l| l.trim() != heading);
    let mut out = String::new();
    if lines.next().is_none() {
        return out;
    }
    for line in lines.take_while(|l| !l.starts_with("## ")) {
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// The type codes in a table cell, in order: P03 Time lanes + P06 Contract grid gives P03, P06.
fn codes(cell: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let bytes = cell.as_bytes();
    for (i, _) in cell.match_indices('P') {
        let digits = bytes.get(i + 1..i + 3);
        let after = bytes.get(i + 3).is_none_or(|b| !b.is_ascii_alphanumeric());
        if let Some(d) = digits.filter(|d| d.iter().all(u8::is_ascii_digit) && after) {
            let code = format!("P{}", String::from_utf8_lossy(d));
            if !found.contains(&code) {
                found.push(code);
            }
        }
    }
    found
}

/// A table row's trimmed cells.
fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|c| c.trim().to_string())
        .collect()
}

/// A table's data rows with their line numbers, without its header and rule lines.
fn rows(lines: &[(usize, &str)]) -> Vec<(usize, Vec<String>)> {
    lines
        .iter()
        .skip(2)
        .map(|(number, l)| (*number, cells(l)))
        .collect()
}

/// The rebuilt weeks' pictures from the repo's map: Theory types, then the learner-fed Practical types.
fn map_topics(map: &str) -> Result<Vec<Value>, ImportError> {
    let mut topics = Vec::new();
    let mut package = String::new();
    let mut table: Vec<(usize, &str)> = Vec::new();
    let flush = |package: &str, table: &mut Vec<(usize, &str)>, topics: &mut Vec<Value>| {
        for (number, cells) in rows(table) {
            let bad = |why: &str| ImportError(format!("pictures/map.md line {number}: {why}"));
            let (topic, theory, practical) = match cells.as_slice() {
                [topic, theory, practical] => (topic.clone(), codes(theory), codes(practical)),
                [day, guide] => (format!("{package} {day}"), codes(guide), Vec::new()),
                other => {
                    return Err(bad(&format!(
                        "a picture row has {} cells; it needs 2 or 3",
                        other.len()
                    )));
                }
            };
            if theory.is_empty() {
                return Err(bad("the row names no picture type"));
            }
            topics.push(json!({"package": package, "topic": topic, "theory": theory, "practical": practical}));
        }
        table.clear();
        Ok(())
    };
    for (number, line) in map.lines().enumerate() {
        if let Some(heading) = line.strip_prefix("## ") {
            flush(&package, &mut table, &mut topics)?;
            package = heading
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_string();
        } else if !package.is_empty() && line.starts_with('|') {
            table.push((number + 1, line));
        }
    }
    flush(&package, &mut table, &mut topics)?;
    Ok(topics)
}

/// Earlier weeks' pictures from study_master's By topic table: the Theory's primary and secondary, the Practical's primary.
fn early_topics(pictures: &str, wanted: &[String]) -> Result<Vec<Value>, ImportError> {
    let names: BTreeMap<String, String> = pictures
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("| P")?;
            let (number, rest) = rest.split_once(": ")?;
            let name = rest.split('|').next()?.trim();
            Some((name.to_string(), format!("P{number}")))
        })
        .collect();
    let mut topics = Vec::new();
    for (number, line) in pictures
        .lines()
        .enumerate()
        .filter(|(_, l)| l.starts_with("| W") || l.starts_with("| P"))
    {
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        let week = cells.first().copied().unwrap_or_default();
        let package = week.split('.').next().unwrap_or_default();
        if !wanted.iter().any(|w| w == package) || !week.contains('.') {
            continue;
        }
        let [_, topic, picture, ..] = cells.as_slice() else {
            return Err(ImportError(format!(
                "{STUDY_MASTER}/pictures.md line {}: a topic row needs its week, topic and pictures",
                number + 1
            )));
        };
        let mut theory: Vec<String> = Vec::new();
        for name in picture.split('+').map(str::trim) {
            let code = names.get(name).ok_or_else(|| {
                ImportError(format!(
                    "{STUDY_MASTER}/pictures.md line {}: picture {name} is not in its type table",
                    number + 1
                ))
            })?;
            theory.push(code.clone());
        }
        let practical: Vec<String> = theory.iter().take(1).cloned().collect();
        topics.push(json!({"package": package, "topic": format!("{week} {topic}"), "theory": theory, "practical": practical}));
    }
    Ok(topics)
}

/// The design folder's files, by their path inside it.
fn design(sources: &Sources) -> Result<BTreeMap<String, String>, ImportError> {
    let mut out = BTreeMap::new();
    let mut plans: Vec<(u64, String, Value)> = Vec::new();
    for (name, text) in sources
        .0
        .iter()
        .filter(|(n, _)| n.starts_with("state/plans/"))
    {
        let mut plan: Value =
            serde_json::from_str(text).map_err(|e| ImportError(format!("{name}: {e}")))?;
        let id = plan["id"].as_str().unwrap_or_default().to_string();
        if !course::is_safe_id(&id) {
            return Err(ImportError(format!(
                "{name}: package id {id} may hold only letters, digits and dashes"
            )));
        }
        let calendar = plan["calendar"].as_u64().unwrap_or(u64::MAX);
        if let Some(fields) = plan.as_object_mut() {
            fields.insert("schema".to_string(), json!(1));
        }
        plans.push((calendar, id, plan));
    }
    plans.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    let mut packages = Vec::new();
    for (_, id, plan) in &plans {
        packages.push(json!({"id": id, "title": plan["objective"]["text"]}));
        out.insert(format!("curriculum/{id}.json"), pretty(plan));
    }
    out.insert(
        "curriculum/curriculum.json".to_string(),
        pretty(&json!({"schema": 1, "packages": packages})),
    );

    let repo_practical = sources.get("templates/practical_template.md");
    let answers = section(repo_practical, "## Answer file");
    if answers.trim().is_empty() {
        return Err(ImportError(
            "templates/practical_template.md has no Answer file section".to_string(),
        ));
    }
    out.insert(
        "templates/theory.md".to_string(),
        sources
            .get(&format!("{STUDY_MASTER}/theory-template.md"))
            .to_string(),
    );
    out.insert(
        "templates/practical.md".to_string(),
        sources
            .get(&format!("{STUDY_MASTER}/practical-template.md"))
            .to_string(),
    );
    out.insert(
        "templates/build-ship.md".to_string(),
        repo_practical.to_string(),
    );
    out.insert(
        "templates/answers.md".to_string(),
        format!("# Answers template\n\n{answers}"),
    );
    out.insert(
        "tone/rules.md".to_string(),
        sources.get("prompts/writer_rules.md").to_string(),
    );
    out.insert("tone/lint.json".to_string(), TONE_LINT.to_string());

    let mut topics = map_topics(sources.get("pictures/map.md"))?;
    let mapped: Vec<String> = topics
        .iter()
        .filter_map(|t| t["package"].as_str().map(str::to_string))
        .collect();
    let w05 = plans.iter().find(|p| p.1 == "W05").map_or(0, |p| p.0);
    let early: Vec<String> = plans
        .iter()
        .filter(|p| p.0 < w05 && !mapped.contains(&p.1))
        .map(|p| p.1.clone())
        .collect();
    let mut first = early_topics(sources.get(&format!("{STUDY_MASTER}/pictures.md")), &early)?;
    first.append(&mut topics);
    out.insert(
        "visualizations/map.json".to_string(),
        pretty(&json!({"schema": 1, "topics": first})),
    );
    out.insert("labs/lab.json".to_string(), LAB.to_string());
    out.insert(
        IMPORT.to_string(),
        pretty(&json!({"schema": 1, "sources": sources.hash()})),
    );
    Ok(out)
}

/// A course.json for a course that has none yet; the learner edits the profile.
fn starter_settings(proof: bool) -> String {
    pretty(&json!({
        "schema": 1,
        "name": "AI Engineering",
        "proof": proof,
        "profile": {"computer": {"os": "linux", "cpu_cores": 8, "memory_gb": 16, "gpu": null}, "hours_per_week": 10},
        "study_days": ["mon", "tue", "wed", "thu", "fri"],
        "line_targets": {"theory": 2500, "practical": 2500, "answers": 1}
    }))
}

/// Copies the course's prior work into the new design folder; a link anywhere in it stops the import.
fn copy_tree(from: &Path, to: &Path) -> Result<(), ImportError> {
    if fs::symlink_metadata(from)
        .map_err(|e| fail(from, e))?
        .is_symlink()
    {
        return Err(fail(from, "prior work may hold no link"));
    }
    fs::create_dir_all(to).map_err(|e| fail(to, e))?;
    for entry in fs::read_dir(from).map_err(|e| fail(from, e))? {
        let entry = entry.map_err(|e| fail(from, e))?;
        let target = to.join(entry.file_name());
        let kind = entry.file_type().map_err(|e| fail(&entry.path(), e))?;
        if kind.is_symlink() {
            return Err(fail(&entry.path(), "prior work may hold no link"));
        }
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target).map_err(|e| fail(&target, e))?;
        }
    }
    Ok(())
}

/// Finishes a swap a crash cut short: restores the old folder when the new one never went live, else drops it.
pub(crate) fn recover(live: &Path, old: &Path) -> Result<(), ImportError> {
    if !old.exists() {
        return Ok(());
    }
    if live.exists() {
        fs::remove_dir_all(old).map_err(|e| fail(old, e))
    } else {
        fs::rename(old, live).map_err(|e| fail(live, e))
    }
}

/// Puts a staged folder live, keeping the old one aside until the new one is in place.
pub(crate) fn swap(staged: &Path, live: &Path, old: &Path) -> Result<(), ImportError> {
    if live.exists() {
        fs::rename(live, old).map_err(|e| fail(live, e))?;
    }
    fs::rename(staged, live).map_err(|e| fail(live, e))?;
    let _removed = fs::remove_dir_all(old);
    Ok(())
}

/// The sources hash the course's design folder was made from, if it has one.
fn imported_from(course: &Path) -> Option<String> {
    let text = fs::read_to_string(course.join("design").join(IMPORT)).ok()?;
    let record: Value = serde_json::from_str(&text).ok()?;
    record["sources"].as_str().map(str::to_string)
}

/// Imports the weekly folder into the course; returns false when the sources are unchanged and nothing was written.
pub fn import(
    weekly: &Path,
    study_master: &Path,
    course: &Path,
    proof: bool,
) -> Result<bool, ImportError> {
    let live = course.join("design");
    let old = course.join(".design-old");
    recover(&live, &old)?;
    let sources = Sources::read(weekly, study_master)?;
    let settings = course.join("course.json");
    if imported_from(course).as_deref() == Some(sources.hash().as_str()) && settings.exists() {
        return Ok(false);
    }
    let files = design(&sources)?;
    let staging: PathBuf = course.join(".import-new");
    let _cleared = fs::remove_dir_all(&staging);
    let settings_text = match fs::read_to_string(&settings) {
        Ok(text) => text,
        Err(_) => starter_settings(proof),
    };
    write(&staging.join("course.json"), &settings_text)?;
    for (path, text) in &files {
        write(&staging.join("design").join(path), text)?;
    }
    if live.join("prior").is_dir() {
        copy_tree(&live.join("prior"), &staging.join("design/prior"))?;
    }
    course::Course::open(&staging).map_err(|e| ImportError(e.to_string()))?;
    swap(&staging.join("design"), &live, &old)?;
    if !settings.exists() {
        write(&settings, &settings_text)?;
    }
    let _removed = fs::remove_dir_all(&staging);
    Ok(true)
}

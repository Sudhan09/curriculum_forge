//! Prior work: earlier weeks' accepted packages, reference code, contracts and the taught-term index, never the target week.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{Contract, Course, CourseError, PackageId, data_error, read_json};

/// Where a test course keeps its earlier weeks' real work.
const PRIOR: &str = "design/prior";
/// The taught-term index inside the prior folder.
const TOPICS: &str = "topics.json";
/// A prior week's contracts file.
const CONTRACTS: &str = "contracts.json";
/// The documents a prior week may hold; a capstone week has a guide instead of a Theory and a Practical.
const PRIOR_DOCUMENTS: [&str; 4] = ["theory", "practical", "answers", "capstone"];

/// A term and the week that first teaches it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TaughtTerm {
    pub term: String,
    pub week: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TopicIndex {
    schema: u32,
    terms: Vec<TaughtTerm>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ContractsFile {
    schema: u32,
    contracts: Vec<Contract>,
}

/// One earlier week's accepted documents, reference code and contracts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PriorWeek {
    pub id: String,
    pub documents: BTreeMap<String, String>,
    pub code: BTreeMap<String, Vec<u8>>,
    pub contracts: Vec<Contract>,
}

/// Everything a package may build on: only weeks before it in the curriculum.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PriorWork {
    pub weeks: Vec<PriorWeek>,
    pub terms: Vec<TaughtTerm>,
}

/// Refuses a path that is a link: prior work is read only from the prior folder's own files.
fn no_link(path: &Path) -> Result<(), CourseError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => {
            Err(data_error(path, "prior work is never read through a link"))
        }
        _ => Ok(()),
    }
}

fn files_under(
    root: &Path,
    folder: &Path,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), CourseError> {
    let entries = fs::read_dir(folder).map_err(|e| data_error(folder, e.to_string()))?;
    for entry in entries {
        let path = entry.map_err(|e| data_error(folder, e.to_string()))?.path();
        no_link(&path)?;
        if path.is_dir() {
            files_under(root, &path, out)?;
        } else {
            let bytes = fs::read(&path).map_err(|e| data_error(&path, e.to_string()))?;
            let relative = path
                .strip_prefix(root)
                .map_err(|e| data_error(&path, e.to_string()))?;
            out.insert(relative.to_string_lossy().replace('\\', "/"), bytes);
        }
    }
    Ok(())
}

/// Checks the prior folder's names at load: every week folder and every indexed week is in the curriculum.
pub(crate) fn check(dir: &Path, ids: &[String]) -> Result<(), CourseError> {
    let folder = dir.join(PRIOR);
    let Ok(entries) = fs::read_dir(&folder) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() && !ids.contains(&name) {
            return Err(data_error(
                &path,
                format!("{name} is not in the curriculum"),
            ));
        }
    }
    let topics = folder.join(TOPICS);
    if topics.exists() {
        let index: TopicIndex = read_json(&topics)?;
        crate::check_schema(&topics, index.schema)?;
        if let Some(term) = index.terms.iter().find(|t| !ids.contains(&t.week)) {
            return Err(data_error(
                &topics,
                format!(
                    "term {} names week {}, not in the curriculum",
                    term.term, term.week
                ),
            ));
        }
    }
    Ok(())
}

impl Course {
    /// The topic index's terms that a week after the target first teaches; the target may not use them yet.
    pub fn terms_after(&self, id: &PackageId) -> Result<Vec<TaughtTerm>, CourseError> {
        let later: Vec<&str> = self
            .curriculum()
            .iter()
            .map(|e| e.id.as_str())
            .skip_while(|week| *week != id.as_str())
            .skip(1)
            .collect();
        let topics = self.dir().join(PRIOR).join(TOPICS);
        no_link(&self.dir().join("design"))?;
        no_link(&self.dir().join(PRIOR))?;
        no_link(&topics)?;
        if !topics.exists() {
            return Ok(Vec::new());
        }
        let index: TopicIndex = read_json(&topics)?;
        Ok(index
            .terms
            .into_iter()
            .filter(|t| later.contains(&t.week.as_str()))
            .collect())
    }

    /// The work of every week before the target, read from the prior folder; the target's own work is never read.
    pub fn prior_for(&self, id: &PackageId) -> Result<PriorWork, CourseError> {
        if !self.curriculum().iter().any(|e| e.id == id.as_str()) {
            return Err(CourseError::UnknownPackage {
                id: id.as_str().to_string(),
            });
        }
        let earlier: Vec<&str> = self
            .curriculum()
            .iter()
            .map(|e| e.id.as_str())
            .take_while(|week| *week != id.as_str())
            .collect();
        let folder = self.dir().join(PRIOR);
        no_link(&self.dir().join("design"))?;
        no_link(&folder)?;
        let mut prior = PriorWork::default();
        for week in &earlier {
            let week_dir = folder.join(week);
            no_link(&week_dir)?;
            if !week_dir.is_dir() {
                continue;
            }
            let mut found = PriorWeek {
                id: (*week).to_string(),
                ..PriorWeek::default()
            };
            for kind in PRIOR_DOCUMENTS {
                let file = week_dir.join(format!("{kind}.md"));
                no_link(&file)?;
                if file.exists() {
                    found
                        .documents
                        .insert(kind.to_string(), crate::store::read_text(&file)?);
                }
            }
            let code = week_dir.join("code");
            no_link(&code)?;
            if code.is_dir() {
                files_under(&code, &code, &mut found.code)?;
            }
            let contracts = week_dir.join(CONTRACTS);
            no_link(&contracts)?;
            if contracts.exists() {
                let file: ContractsFile = read_json(&contracts)?;
                crate::check_schema(&contracts, file.schema)?;
                found.contracts = file.contracts;
            }
            prior.weeks.push(found);
        }
        let topics = folder.join(TOPICS);
        no_link(&topics)?;
        if topics.exists() {
            let index: TopicIndex = read_json(&topics)?;
            prior.terms = index
                .terms
                .into_iter()
                .filter(|t| earlier.contains(&t.week.as_str()))
                .collect();
        }
        Ok(prior)
    }
}

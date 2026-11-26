//! The dependency map: what each made file was made from, and what a change makes stale.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::flow::DOCUMENTS;
use crate::{Package, SCHEMA};

/// made.json: for each made file, the hash of every input it was made from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MadeFrom {
    pub schema: u32,
    pub made: BTreeMap<String, BTreeMap<String, String>>,
}

/// The current code and rule-data hash of one check, and its mode; a stored report counts only while all match.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckVersion {
    pub implementation_hash: String,
    pub rule_data_hash: String,
    /// "judging" or "shadow"; empty in records written before modes were bound.
    #[serde(default)]
    pub mode: String,
}

/// What a change made stale: the recordings and the visualizations they feed, documents, and check reports.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stale {
    pub recordings: bool,
    pub visualizations: bool,
    pub documents: Vec<&'static str>,
    pub checks: Vec<String>,
}

/// The inputs a made file depends on, by the dependency map's rules.
fn depends_on(path: &str, input: &str) -> bool {
    let code = input.starts_with("code/");
    let runs = input.starts_with("runs/");
    match path {
        p if p.starts_with("runs/") => code,
        "drafts/answers.md" => {
            code || runs || input == "brief.json" || input == "drafts/practical.md"
        }
        p if p.starts_with("drafts/") => code || runs || input == "brief.json",
        p if p.starts_with("visualizations/") => runs,
        _ => false,
    }
}

/// The inputs a made file has in an index, with their hashes.
pub(crate) fn inputs_in(index: &BTreeMap<String, String>, path: &str) -> BTreeMap<String, String> {
    index
        .iter()
        .filter(|(input, _)| depends_on(path, input))
        .map(|(input, hash)| (input.clone(), hash.clone()))
        .collect()
}

impl Package {
    /// The inputs a made file has now, with their hashes.
    pub(crate) fn inputs_of(&self, path: &str) -> BTreeMap<String, String> {
        inputs_in(&self.state.index, path)
    }

    pub(crate) fn made_from(&self) -> MadeFrom {
        self.read("made.json")
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(MadeFrom {
                schema: SCHEMA,
                made: BTreeMap::new(),
            })
    }

    /// made.json with these paths recorded as made from the given inputs.
    pub(crate) fn made_now(&self, made: &[(String, BTreeMap<String, String>)]) -> MadeFrom {
        let mut record = self.made_from();
        for (path, inputs) in made {
            record.made.insert(path.clone(), inputs.clone());
        }
        record
    }

    /// Whether a committed made file's inputs changed since it was made; a file with no record is stale.
    fn is_stale(&self, record: &MadeFrom, path: &str) -> bool {
        record.made.get(path) != Some(&self.inputs_of(path))
    }

    /// Lets stored check reports count only while they match the checks' current code and rule data.
    pub fn use_check_versions(&mut self, versions: BTreeMap<String, CheckVersion>) {
        self.check_versions = Some(versions);
    }

    /// Lets a stored report that names evidence from outside the package count only while that evidence is current.
    pub fn use_evidence(&mut self, evidence: BTreeMap<String, String>) {
        self.evidence = Some(evidence);
    }

    /// Everything a change has made stale, by the dependency map and the checks' judged hashes.
    pub fn stale(&self) -> Stale {
        let record = self.made_from();
        let index = &self.state.index;
        let recordings = index
            .keys()
            .filter(|p| p.starts_with("runs/"))
            .any(|p| self.is_stale(&record, p));
        let documents = DOCUMENTS
            .into_iter()
            .filter(|kind| {
                let path = format!("drafts/{kind}.md");
                index.contains_key(&path) && (recordings || self.is_stale(&record, &path))
            })
            .collect();
        Stale {
            recordings,
            visualizations: recordings,
            documents,
            checks: self.stale_checks(),
        }
    }
}

//! Tailoring after commit: at most three attempts before the deadline, each either dropped or a new certified version.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::flow::{CommitRecord, DOCUMENTS};

fn json_bytes<T: Serialize>(value: &T) -> Vec<u8> {
    serde_json::to_vec_pretty(value).unwrap_or_default()
}
use crate::{Package, SCHEMA, VerifiedPage};

/// Tailoring attempts a committed package may start.
pub const MAX_TAILORING: u32 = 3;

/// What a tailoring attempt ended with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tailoring {
    /// The Coach proposed no change, so tailoring stops.
    NoChange,
    /// The attempt's job died, went untaken or ran into the deadline; it still counts as used.
    Dead,
    /// The passing changes, every check over the whole candidate, its page, and whether the disk has room.
    Changed(TailoredVersion),
}

/// A tailored candidate: changed drafts only, with the whole package's check reports and page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TailoredVersion {
    pub files: BTreeMap<String, Vec<u8>>,
    pub reports: BTreeMap<String, Vec<u8>>,
    pub page: VerifiedPage,
    pub room: bool,
    pub review: Option<ChangeReview>,
}

/// A fresh Reviewer's verdict on a tailored candidate, named by job so the change's author can't judge it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeReview {
    pub author_job: String,
    pub reviewer_job: String,
    pub approved: bool,
    pub evidence: String,
}

/// One attempt's record: started, then its result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attempt {
    pub number: u32,
    pub result: Option<String>,
}

/// tailoring.json: every attempt started, and the attempt whose version is the newest certified one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TailoringRecord {
    pub schema: u32,
    pub attempts: Vec<Attempt>,
    pub newest: Option<u32>,
}

impl TailoringRecord {
    /// The attempt started but not finished, if any.
    pub fn open(&self) -> Option<u32> {
        self.attempts
            .iter()
            .find(|a| a.result.is_none())
            .map(|a| a.number)
    }
}

/// The result names tailoring.json keeps.
pub(crate) const NO_CHANGE: &str = "no_change";
pub(crate) const DEAD: &str = "dead";
pub(crate) const CHANGED: &str = "changed";
pub(crate) const DROPPED: &str = "dropped";

impl Package {
    /// Tells the package the time, so tailoring knows whether the deadline has passed; unknown means it has.
    pub fn use_time(&mut self, now_unix: u64) {
        self.now_unix = Some(now_unix);
    }

    /// The tailoring record; empty before the first attempt.
    pub fn tailoring(&self) -> TailoringRecord {
        self.read("tailoring.json")
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(TailoringRecord {
                schema: SCHEMA,
                ..TailoringRecord::default()
            })
    }

    /// Whether time is left before the commit's deadline; with no time told, none is.
    pub(crate) fn time_left(&self) -> bool {
        let deadline = self
            .read("commit.json")
            .and_then(|b| serde_json::from_slice::<CommitRecord>(&b).ok())
            .map(|c| c.deadline_unix);
        matches!((self.now_unix, deadline), (Some(now), Some(deadline)) if now < deadline)
    }

    /// The pending folder of the newest certified version: a tailored one if any change passed, else the prepared one.
    pub(crate) fn newest_pending(&self, record: &TailoringRecord) -> String {
        let version = self.state.version + 1;
        match record.newest {
            Some(n) => format!("delivered/v{version}.a{n}.pending"),
            None => format!("delivered/v{version}.pending"),
        }
    }

    /// The candidate's drafts: the newest certified ones with the attempt's changes in place.
    fn candidate(&self, changes: &BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Vec<u8>> {
        let record = self.tailoring();
        let pending = self.newest_pending(&record);
        let mut drafts: BTreeMap<String, Vec<u8>> = DOCUMENTS
            .iter()
            .filter_map(|kind| {
                let bytes = self.read(&format!("{pending}/{kind}.md"))?;
                Some((format!("drafts/{kind}.md"), bytes))
            })
            .collect();
        for (path, bytes) in changes {
            if drafts.contains_key(path) {
                drafts.insert(path.clone(), bytes.clone());
            }
        }
        drafts
    }

    /// The attempt's writes when its candidate passes as a whole package with room to spare; None drops it.
    pub(crate) fn tailored_writes(
        &self,
        number: u32,
        version: &TailoredVersion,
    ) -> Option<BTreeMap<String, Vec<u8>>> {
        let drafts = self.candidate(&version.files);
        let mut judged: BTreeMap<String, String> = drafts
            .iter()
            .map(|(p, b)| (p.clone(), files::FileHash::of(b).to_string()))
            .collect();
        judged.extend(
            self.state
                .index
                .iter()
                .filter(|(p, _)| p.starts_with("code/"))
                .map(|(p, h)| (p.clone(), h.clone())),
        );
        let current = self.current_checks();
        let every_check = !current.is_empty()
            && current.iter().all(|(name, check)| {
                version.reports.get(name).is_some_and(|bytes| {
                    let report: serde_json::Value =
                        serde_json::from_slice(bytes).unwrap_or_default();
                    let judging = report["mode"] == "judging";
                    let same = serde_json::from_value::<BTreeMap<String, String>>(
                        report["judged"].clone(),
                    )
                    .is_ok_and(|j| j == judged);
                    let this_version = report["implementation_hash"]
                        == check.implementation_hash.as_str()
                        && report["rule_data_hash"] == check.rule_data_hash.as_str();
                    same && this_version && (!judging || report["passed"] == true)
                })
            });
        let reviewed = version.review.as_ref().is_some_and(|r| {
            r.approved
                && !r.author_job.is_empty()
                && !r.reviewer_job.is_empty()
                && r.author_job != r.reviewer_job
                && !r.evidence.trim().is_empty()
        });
        if !version.room || version.files.is_empty() || !every_check || !reviewed {
            return None;
        }
        let folder = format!("tailoring/a{number}");
        let pending = format!("delivered/v{}.a{number}.pending", self.state.version + 1);
        let mut writes = BTreeMap::new();
        for (path, bytes) in &drafts {
            if let Some(name) = path.strip_prefix("drafts/") {
                writes.insert(format!("{pending}/{name}"), bytes.clone());
            }
        }
        for (path, bytes) in &version.files {
            writes.insert(format!("{folder}/{path}"), bytes.clone());
        }
        for (name, report) in &version.reports {
            writes.insert(format!("{folder}/checks/{name}.json"), report.clone());
        }
        writes.insert(
            format!("{pending}/page.html"),
            version.page.bytes().to_vec(),
        );
        writes.insert(format!("{folder}/review.json"), json_bytes(&version.review));
        judged.insert(
            "page/page.html".to_string(),
            files::FileHash::of(version.page.bytes()).to_string(),
        );
        let certificate = crate::Certificate {
            schema: SCHEMA,
            package: self.state.package.clone(),
            files: judged,
            checks: current,
            previous: self.previous.clone(),
            evidence: self.evidence.clone().unwrap_or_default(),
        };
        writes.insert(
            format!("{folder}/certificate.json"),
            json_bytes(&certificate),
        );
        Some(writes)
    }
}

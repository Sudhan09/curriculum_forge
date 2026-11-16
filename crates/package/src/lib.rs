//! A package's lifecycle and the rules for clean, conditions, closure and invalidation; decides the next action.

pub mod admission;
mod conditions;
mod flow;
mod orders;
mod pause;
mod repair;
mod stale;
mod store;
mod tailor;
mod usage;

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use course::{Course, PackageId};
use files::{FileHash, FilesError};
use serde::{Deserialize, Serialize};

pub use conditions::{
    Actor, ChartError, Condition, ConditionChange, ConditionStatus, Finding, FindingId, MAX_TRIES,
};
pub use flow::{
    Action, AdmissionFacts, Certificate, CommitRecord, DOCUMENTS, Examination, FileHashes,
    MAX_REPLAY_REFUSALS, REPORT, RESERVE_BYTES, Recordings, Refusal, ReviewFindings,
    ReviewerSession, SessionOutcome, StepOutcome,
};
pub use orders::{CODE, MAX_ORDERS, MAX_ROUNDS, MAX_SESSIONS, Measure, Order};
pub use pause::{
    AUTOMATIC_WAIT_SECONDS, FAULT_FIRST_WAIT_SECONDS, HOURLY_SECONDS, PauseKind, PauseRecord,
};
pub use repair::{
    Change, Closure, ConditionsFile, DEPENDENCY, Repair, RepairMark, ReviewVerdict, SecondOpinion,
    Verdict,
};
pub use stale::{CheckVersion, MadeFrom, Stale};
pub use store::CommitStage;
pub use tailor::{
    Attempt, ChangeReview, MAX_TAILORING, TailoredVersion, Tailoring, TailoringRecord,
};
pub use usage::{USAGE_TARGET_TOKENS, UsageEntry, UsageLedger, UsageState, UsageSummary, Whose};

/// The schema number of every package file in round 1.
pub const SCHEMA: u32 = 1;

/// Why a package could not be read or changed.
#[derive(Debug)]
pub enum PackageError {
    /// state.json or another package file is unreadable or has an unknown schema.
    Data { file: PathBuf, reason: String },
    /// A read or write failed, or the disk is full.
    Files(FilesError),
    /// An outcome that doesn't fit the next action; the engine treats it as a bug.
    OutcomeRejected { action: String, why: String },
    /// A pause asked for outside preparation; only preparation pauses.
    NotInProgress,
}

impl PackageError {
    pub(crate) fn data(file: &Path, reason: String) -> PackageError {
        PackageError::Data {
            file: file.to_path_buf(),
            reason,
        }
    }
}

impl fmt::Display for PackageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PackageError::Data { file, reason } => {
                write!(f, "package data unreadable in {}: {reason}", file.display())
            }
            PackageError::Files(e) => write!(f, "{e}"),
            PackageError::OutcomeRejected { action, why } => {
                write!(f, "an outcome doesn't fit {action}: {why}")
            }
            PackageError::NotInProgress => {
                write!(f, "only a package in preparation can pause")
            }
        }
    }
}

impl std::error::Error for PackageError {}

/// The package's one phase field, which replaces flags that could disagree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Preparing,
    Paused,
    Ready,
    Committed,
    Delivered,
}

/// state.json: the phase, the last committed step and the index of committed files with their hashes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub schema: u32,
    pub package: String,
    pub phase: Phase,
    pub step: u64,
    /// The steps that only recorded usage; a job id counts the other steps, so recording usage never moves it.
    #[serde(default)]
    pub usage_steps: u64,
    pub requested: bool,
    pub version: u32,
    pub index: BTreeMap<String, String>,
}

/// A reading page that page::build verified; certification and delivery take nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedPage(Vec<u8>);

impl VerifiedPage {
    /// Only page::build calls this, after verifying the page; a repository test holds every other crate to it.
    #[doc(hidden)]
    pub fn sealed_by_page(bytes: Vec<u8>) -> VerifiedPage {
        VerifiedPage(bytes)
    }

    /// The page's bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// The page's bytes, taken.
    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

/// What a package shows to status readers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    pub phase: Phase,
    pub step: u64,
    pub requested: bool,
}

/// One package's folder and its committed state.
#[derive(Debug)]
pub struct Package {
    id: PackageId,
    dir: PathBuf,
    state: State,
    check_versions: Option<BTreeMap<String, stale::CheckVersion>>,
    /// Hashes of what checks read outside the package's files, such as its job manifests, by the name reports use.
    evidence: Option<BTreeMap<String, String>>,
    previous: Option<String>,
    now_unix: Option<u64>,
    forge_version: Option<String>,
}

impl Package {
    /// The package's folder inside the course.
    fn folder(course: &Course, id: &PackageId) -> PathBuf {
        course.dir().join("packages").join(id.as_str())
    }

    /// Leaves the learner's start request for the job that holds the course lock; safe without the lock.
    pub fn ask(course: &Course, id: &PackageId) -> Result<(), PackageError> {
        store::leave_request(&Package::folder(course, id))
    }

    /// The hash of the previous package's delivered mark, which this package's certificate binds.
    fn previous_delivered(course: &Course, id: &PackageId) -> Option<String> {
        let entries = course.curriculum();
        let at = entries.iter().position(|e| e.id == id.as_str())?;
        let previous = entries.get(at.checked_sub(1)?)?;
        let folder = course.dir().join("packages").join(&previous.id);
        store::read_file(&folder, "delivered/current").map(|b| FileHash::of(&b).to_string())
    }

    /// Every package in the curriculum whose start request waits, in curriculum order.
    pub fn waiting(course: &Course) -> Vec<PackageId> {
        course
            .curriculum()
            .iter()
            .filter_map(|entry| PackageId::parse(course, &entry.id).ok())
            .filter(|id| Package::asked(course, id))
            .collect()
    }

    /// Whether a start request waits for the job to take it.
    pub fn asked(course: &Course, id: &PackageId) -> bool {
        store::request_waits(&Package::folder(course, id))
    }

    /// Opens a package under the course lock: finishes any cut-short commit, then takes a waiting start request.
    pub fn open(course: &Course, id: &PackageId) -> Result<Package, PackageError> {
        let dir = Package::folder(course, id);
        store::make_folder(&dir)?;
        let found = store::recover(&dir, store::read_state(&dir)?)?;
        store::recover_publication(&dir)?;
        let found = match found {
            Some(_) => store::read_state(&dir)?,
            None => None,
        };
        let state = match found {
            Some(state) => state,
            None => {
                let state = State {
                    schema: SCHEMA,
                    package: id.as_str().to_string(),
                    phase: Phase::Preparing,
                    step: 0,
                    usage_steps: 0,
                    requested: false,
                    version: 0,
                    index: BTreeMap::new(),
                };
                store::write_state(&dir, &state)?;
                state
            }
        };
        for (path, hash) in &state.index {
            let intact =
                store::read_file(&dir, path).is_some_and(|b| FileHash::of(&b).as_str() == hash);
            if !intact {
                return Err(PackageError::data(
                    &dir.join(path),
                    "a committed file is missing or no longer matches its hash".to_string(),
                ));
            }
        }
        let mut package = Package {
            id: id.clone(),
            dir,
            state,
            check_versions: None,
            evidence: None,
            previous: Package::previous_delivered(course, id),
            now_unix: None,
            forge_version: None,
        };
        if store::request_waits(&package.dir) {
            package.request()?;
            store::take_request(&package.dir)?;
        }
        Ok(package)
    }

    /// The package's id.
    pub fn id(&self) -> &PackageId {
        &self.id
    }

    /// The package folder.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The committed state; changed only by a commit.
    pub fn state(&self) -> &State {
        &self.state
    }

    /// The steps that moved the package's work, leaving out usage records; job ids are made from it.
    pub fn work_step(&self) -> u64 {
        self.state.step - self.state.usage_steps
    }

    /// Phase, step and request, read without changing anything.
    pub fn status(&self) -> Status {
        Status {
            phase: self.state.phase,
            step: self.state.step,
            requested: self.state.requested,
        }
    }

    /// A committed file's bytes; a file the index doesn't list, or whose hash differs, doesn't exist.
    pub fn read(&self, relative: &str) -> Option<Vec<u8>> {
        let hash = self.state.index.get(relative)?;
        let bytes = store::read_file(&self.dir, relative)?;
        (FileHash::of(&bytes).as_str() == hash).then_some(bytes)
    }

    /// Commits one step: its files and its next state land together, or not at all.
    pub fn commit(
        &mut self,
        writes: &BTreeMap<String, Vec<u8>>,
        next: State,
    ) -> Result<(), PackageError> {
        self.commit_until(writes, next, CommitStage::Done)
    }

    /// Delivers the newest durable candidate at once by renames only: a committed package's way out when a step fails.
    pub fn deliver_now(&mut self) -> Result<(), PackageError> {
        if self.state.phase != Phase::Committed {
            return Err(PackageError::NotInProgress);
        }
        let publishes = |path: &str| {
            path.starts_with("delivered/")
                || [store::PUBLICATION, store::NEXT_STATE].contains(&path)
        };
        if let Some(path) = self
            .state
            .index
            .keys()
            .find(|path| publishes(path) && self.read(path).is_none())
        {
            return Err(PackageError::data(
                &self.dir.join(path),
                "a file delivery needs no longer matches its certified hash".to_string(),
            ));
        }
        self.publish_until(CommitStage::Done)
    }

    /// Runs delivery's renames only up to a stage; tests use it to stand in for a crash mid-publication.
    pub fn publish_until(&mut self, stop_after: CommitStage) -> Result<(), PackageError> {
        store::publish_until(&self.dir, stop_after)?;
        if stop_after == CommitStage::Done
            && let Some(state) = store::read_state(&self.dir)?
        {
            self.state = state;
        }
        Ok(())
    }

    /// Runs the commit protocol only up to a stage; tests use it to stand in for a crash.
    pub fn commit_until(
        &mut self,
        writes: &BTreeMap<String, Vec<u8>>,
        next: State,
        stop_after: CommitStage,
    ) -> Result<(), PackageError> {
        let step = self.state.step + 1;
        let refreshed;
        let mut writes = writes;
        if self.state.phase == Phase::Committed
            && next.phase == Phase::Committed
            && !writes.contains_key(store::NEXT_STATE)
        {
            let pending = self.newest_pending(&self.tailoring());
            let mut all = writes.clone();
            all.extend(self.publication_files(&next, writes, &pending));
            refreshed = all;
            writes = &refreshed;
        }
        let committed = store::commit_until(&self.dir, step, writes, next, stop_after)?;
        if stop_after == CommitStage::Done {
            self.state = committed;
        }
        Ok(())
    }
}

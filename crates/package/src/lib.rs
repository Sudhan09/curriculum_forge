//! A package's lifecycle and the rules for clean, conditions, closure and invalidation; decides the next action.

mod conditions;
mod flow;
mod repair;
mod store;

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use course::{Course, PackageId};
use files::{FileHash, FilesError};
use serde::{Deserialize, Serialize};

pub use conditions::{
    Actor, ChartError, Condition, ConditionChange, ConditionStatus, Finding, FindingId, MAX_TRIES,
};
pub use flow::{
    Action, AdmissionFacts, Certificate, CommitRecord, DOCUMENTS, Examination, Recordings,
    SessionOutcome, StepOutcome,
};
pub use repair::{
    Closure, ConditionsFile, Repair, RepairMark, ReviewVerdict, SecondOpinion, Verdict,
};
pub use store::CommitStage;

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
    pub requested: bool,
    pub version: u32,
    pub index: BTreeMap<String, String>,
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
}

impl Package {
    /// Opens a package, creating its folder on first use and finishing any commit a crash cut short.
    pub fn open(course: &Course, id: &PackageId) -> Result<Package, PackageError> {
        let dir = course.dir().join("packages").join(id.as_str());
        fs::create_dir_all(&dir).map_err(|e| {
            PackageError::Files(FilesError::Io {
                path: dir.clone(),
                source: e,
            })
        })?;
        let found = store::recover(&dir, store::read_state(&dir)?)?;
        let state = match found {
            Some(state) => state,
            None => {
                let state = State {
                    schema: SCHEMA,
                    package: id.as_str().to_string(),
                    phase: Phase::Preparing,
                    step: 0,
                    requested: false,
                    version: 0,
                    index: BTreeMap::new(),
                };
                store::write_state(&dir, &state)?;
                state
            }
        };
        Ok(Package {
            id: id.clone(),
            dir,
            state,
        })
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
        let bytes = fs::read(self.dir.join(relative)).ok()?;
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

    /// Runs the commit protocol only up to a stage; tests use it to stand in for a crash.
    pub fn commit_until(
        &mut self,
        writes: &BTreeMap<String, Vec<u8>>,
        next: State,
        stop_after: CommitStage,
    ) -> Result<(), PackageError> {
        let step = self.state.step + 1;
        let committed = store::commit_until(&self.dir, step, writes, next, stop_after)?;
        if stop_after == CommitStage::Done {
            self.state = committed;
        }
        Ok(())
    }
}

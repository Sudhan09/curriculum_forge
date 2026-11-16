//! Pauses in preparation: their kinds and wake times, and the way back to the paused step.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::flow::Action;
use crate::{Package, PackageError, Phase, SCHEMA};

/// The first wait after an engine fault; later waits for the same step are hourly.
pub const FAULT_FIRST_WAIT_SECONDS: u64 = 10 * 60;
/// The wait after the first retry of a fault, and every automatic pause's wait.
pub const HOURLY_SECONDS: u64 = 60 * 60;
/// An automatic pause (lab, disk, private folder) waits this long before it tries again.
pub const AUTOMATIC_WAIT_SECONDS: u64 = 10 * 60;

/// Why preparation paused, which decides how it resumes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PauseKind {
    Automatic,
    Learner,
    EngineFault,
}

/// pause.json: the pause's kind, reason, the action it stopped and when it wakes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PauseRecord {
    pub schema: u32,
    pub kind: PauseKind,
    pub reason: String,
    pub action: String,
    pub retries: u32,
    pub wake_unix: Option<u64>,
    pub forge_version: Option<String>,
    /// Whether the package was ready when it paused, so resuming returns it there.
    #[serde(default)]
    pub from_ready: bool,
}

const PAUSE: &str = "pause.json";
const LAST_PAUSE: &str = "last-pause.json";

fn json<T: Serialize>(value: &T) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(value).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

impl Package {
    /// Tells the package which forge runs it, so a newer forge resumes a fault pause at once.
    pub fn use_forge_version(&mut self, version: &str) {
        self.forge_version = Some(version.to_string());
    }

    /// The pause in force, if any.
    pub fn pause_record(&self) -> Option<PauseRecord> {
        self.read(PAUSE)
            .and_then(|b| serde_json::from_slice(&b).ok())
    }

    /// A new pause for the step next_action names; a fault on the same step again waits an hour, not ten minutes.
    pub(crate) fn new_pause(&self, kind: PauseKind, reason: &str, action: &Action) -> PauseRecord {
        let action = format!("{action:?}");
        let last: Option<PauseRecord> = self
            .read(LAST_PAUSE)
            .and_then(|b| serde_json::from_slice(&b).ok());
        let retries = match last {
            Some(l) if kind == PauseKind::EngineFault && l.kind == kind && l.action == action => {
                l.retries + 1
            }
            _ => 0,
        };
        let wait = match kind {
            PauseKind::Learner => None,
            PauseKind::Automatic => Some(AUTOMATIC_WAIT_SECONDS),
            PauseKind::EngineFault if retries == 0 => Some(FAULT_FIRST_WAIT_SECONDS),
            PauseKind::EngineFault => Some(HOURLY_SECONDS),
        };
        PauseRecord {
            schema: SCHEMA,
            kind,
            reason: reason.to_string(),
            action,
            retries,
            wake_unix: wait.and_then(|w| self.now_unix.map(|now| now + w)),
            forge_version: self.forge_version.clone(),
            from_ready: self.state.phase == crate::Phase::Ready,
        }
    }

    /// Whether the pause in force may end now: its wake time passed, or a newer forge met a fault pause.
    pub(crate) fn may_resume(&self) -> bool {
        let Some(record) = self.pause_record() else {
            return true;
        };
        let woke =
            matches!((self.now_unix, record.wake_unix), (Some(now), Some(wake)) if now >= wake);
        let newer = record.kind == PauseKind::EngineFault
            && self.forge_version.is_some()
            && self.forge_version != record.forge_version;
        record.kind != PauseKind::Learner && (woke || newer)
    }

    /// Pauses a preparing or ready package at its current step; a committed or delivered one can't pause.
    pub fn pause(&mut self, kind: PauseKind, reason: &str) -> Result<(), PackageError> {
        match self.state.phase {
            Phase::Paused => return Ok(()),
            Phase::Preparing | Phase::Ready => {}
            _ => return Err(PackageError::NotInProgress),
        }
        let record = self.new_pause(kind, reason, &self.next_action());
        let mut next = self.state.clone();
        next.phase = Phase::Paused;
        self.commit(&BTreeMap::from([(PAUSE.to_string(), json(&record))]), next)
    }

    /// Returns a paused package to the step it stopped at; resuming twice changes nothing.
    pub fn resume(&mut self) -> Result<(), PackageError> {
        if self.state.phase != Phase::Paused {
            return Ok(());
        }
        let (next, writes) = self.resumed();
        self.commit(&writes, next)
    }

    /// The state and writes that end the pause in force.
    pub(crate) fn resumed(&self) -> (crate::State, BTreeMap<String, Vec<u8>>) {
        let mut next = self.state.clone();
        let ready = self.pause_record().is_some_and(|r| r.from_ready);
        next.phase = if ready {
            Phase::Ready
        } else {
            Phase::Preparing
        };
        next.index.remove(PAUSE);
        let writes = self
            .read(PAUSE)
            .map(|bytes| BTreeMap::from([(LAST_PAUSE.to_string(), bytes)]))
            .unwrap_or_default();
        (next, writes)
    }
}

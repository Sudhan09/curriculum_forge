//! The package folder's storage: state.json as the one commit point, and the redo journal.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use files::{FileHash, FilesError};
use serde::{Deserialize, Serialize};

use crate::{PackageError, State};

/// How far the commit protocol runs; anything short of Done stands in for a crash.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CommitStage {
    TempFilesWritten,
    JournalWritten,
    FirstFileRenamed,
    FilesRenamed,
    StateWritten,
    Done,
}

/// One planned file move of a step's commit.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Move {
    temp: String,
    target: String,
    hash: String,
}

/// commit-N.json: what step N writes, and the state it ends in.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    schema: u32,
    step: u64,
    moves: Vec<Move>,
    state: State,
}

pub(crate) const STATE_FILE: &str = "state.json";
const TEMP_MARK: &str = ".forge-tmp-";

fn io(e: FilesError) -> PackageError {
    PackageError::Files(e)
}

fn std_io(path: &Path, e: std::io::Error) -> PackageError {
    PackageError::Files(if e.kind() == std::io::ErrorKind::StorageFull {
        FilesError::DiskFull {
            path: path.to_path_buf(),
        }
    } else {
        FilesError::Io {
            path: path.to_path_buf(),
            source: e,
        }
    })
}

fn journal_name(step: u64) -> String {
    format!("commit-{step}.json")
}

fn write_durable(path: &Path, bytes: &[u8]) -> Result<(), PackageError> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| std_io(folder, e))?;
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .map_err(|e| std_io(path, e))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| std_io(path, e))
}

fn sync_folder(folder: &Path) -> Result<(), PackageError> {
    File::open(folder)
        .and_then(|f| f.sync_all())
        .map_err(|e| std_io(folder, e))
}

/// Writes a step's files and its next state through the redo journal, stopping early only to stand in for a crash.
pub(crate) fn commit_until(
    dir: &Path,
    step: u64,
    writes: &BTreeMap<String, Vec<u8>>,
    mut next: State,
    stop_after: CommitStage,
) -> Result<State, PackageError> {
    let mut moves = Vec::new();
    let publication = |path: &str| [PUBLICATION, NEXT_STATE].contains(&path);
    let ordered = writes
        .iter()
        .filter(|(path, _)| !publication(path))
        .chain(writes.iter().filter(|(path, _)| publication(path)));
    for (target, bytes) in ordered {
        let temp = format!("{target}{TEMP_MARK}{step}");
        write_durable(&dir.join(&temp), bytes)?;
        let hash = FileHash::of(bytes).to_string();
        next.index.insert(target.clone(), hash.clone());
        moves.push(Move {
            temp,
            target: target.clone(),
            hash,
        });
    }
    next.step = step;
    if stop_after == CommitStage::TempFilesWritten {
        return Ok(next);
    }
    let journal = Journal {
        schema: crate::SCHEMA,
        step,
        moves,
        state: next.clone(),
    };
    let text =
        serde_json::to_vec_pretty(&journal).map_err(|e| PackageError::data(dir, e.to_string()))?;
    files::write_atomic(&dir.join(journal_name(step)), &text).map_err(io)?;
    if stop_after == CommitStage::JournalWritten {
        return Ok(next);
    }
    finish(dir, &journal, stop_after)?;
    Ok(next)
}

/// Steps 3 to 5 of a commit: renames, state.json with the commit mark, then the journal deleted.
fn finish(dir: &Path, journal: &Journal, stop_after: CommitStage) -> Result<(), PackageError> {
    for m in &journal.moves {
        let temp = dir.join(&m.temp);
        let target = dir.join(&m.target);
        if temp.exists() {
            let kept = dir.join(kept_name(&m.target, journal.step));
            if target.is_file() && !kept.exists() {
                fs::hard_link(&target, &kept).map_err(|e| std_io(&kept, e))?;
            }
            fs::rename(&temp, &target).map_err(|e| std_io(&target, e))?;
            if let Some(folder) = target.parent() {
                sync_folder(folder)?;
            }
            if stop_after == CommitStage::FirstFileRenamed {
                return Ok(());
            }
        } else if files::hash_file(&target)
            .ok()
            .map(|h| h.to_string())
            .as_deref()
            != Some(m.hash.as_str())
        {
            return Err(PackageError::data(
                &target,
                "the journal's file is neither staged nor in place".to_string(),
            ));
        }
    }
    if stop_after == CommitStage::FilesRenamed {
        return Ok(());
    }
    write_state(dir, &journal.state)?;
    if stop_after == CommitStage::StateWritten {
        return Ok(());
    }
    let path = dir.join(journal_name(journal.step));
    fs::remove_file(&path).map_err(|e| std_io(&path, e))?;
    for m in &journal.moves {
        fs::remove_file(dir.join(kept_name(&m.target, journal.step))).ok();
    }
    Ok(())
}

/// Where a commit keeps the file a move replaces, until the commit ends or is dropped.
fn kept_name(target: &str, step: u64) -> String {
    format!("{target}{TEMP_MARK}kept-{step}")
}

/// Undoes a dropped commit: every replaced file comes back, and every file it added goes.
fn put_back(dir: &Path, journal: &Journal, state: &State) -> Result<(), PackageError> {
    for m in journal.moves.iter().rev() {
        let target = dir.join(&m.target);
        let kept = dir.join(kept_name(&m.target, journal.step));
        if kept.exists() {
            fs::rename(&kept, &target).map_err(|e| std_io(&target, e))?;
        } else if !state.index.contains_key(&m.target)
            && target.is_file()
            && files::hash_file(&target).is_ok_and(|h| h.to_string() == m.hash)
        {
            fs::remove_file(&target).map_err(|e| std_io(&target, e))?;
        } else {
            continue;
        }
        if let Some(folder) = target.parent() {
            sync_folder(folder)?;
        }
    }
    Ok(())
}

const REQUEST_FILE: &str = "start.request";

pub(crate) fn make_folder(dir: &Path) -> Result<(), PackageError> {
    fs::create_dir_all(dir).map_err(|e| std_io(dir, e))
}

pub(crate) fn read_file(dir: &Path, relative: &str) -> Option<Vec<u8>> {
    fs::read(dir.join(relative)).ok()
}

pub(crate) fn leave_request(dir: &Path) -> Result<(), PackageError> {
    make_folder(dir)?;
    files::write_atomic(&dir.join(REQUEST_FILE), b"start\n").map_err(io)
}

pub(crate) fn request_waits(dir: &Path) -> bool {
    dir.join(REQUEST_FILE).is_file()
}

pub(crate) fn take_request(dir: &Path) -> Result<(), PackageError> {
    let path = dir.join(REQUEST_FILE);
    match fs::remove_file(&path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(std_io(&path, e)),
        _ => Ok(()),
    }
}

pub(crate) fn write_state(dir: &Path, state: &State) -> Result<(), PackageError> {
    let text =
        serde_json::to_vec_pretty(state).map_err(|e| PackageError::data(dir, e.to_string()))?;
    files::write_atomic(&dir.join(STATE_FILE), &text).map_err(io)
}

pub(crate) fn read_state(dir: &Path) -> Result<Option<State>, PackageError> {
    let path = dir.join(STATE_FILE);
    match fs::read(&path) {
        Ok(bytes) => {
            let state: State = serde_json::from_slice(&bytes)
                .map_err(|e| PackageError::data(&path, e.to_string()))?;
            if state.schema != crate::SCHEMA {
                return Err(PackageError::data(
                    &path,
                    format!("unknown schema {}", state.schema),
                ));
            }
            Ok(Some(state))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(std_io(&path, e)),
    }
}

/// On open: replays journals whose commit mark is missing, deletes finished journals and orphan temporary files.
pub(crate) fn recover(dir: &Path, state: Option<State>) -> Result<Option<State>, PackageError> {
    let mut state = state;
    let mut journals: Vec<(u64, PathBuf)> = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| std_io(dir, e))? {
        let entry = entry.map_err(|e| std_io(dir, e))?;
        let name = entry.file_name().to_string_lossy().to_string();
        if let Some(step) = name
            .strip_prefix("commit-")
            .and_then(|r| r.strip_suffix(".json"))
        {
            let step = step.parse().map_err(|_| {
                PackageError::data(&entry.path(), "a journal with no step".to_string())
            })?;
            journals.push((step, entry.path()));
        }
    }
    journals.sort();
    let mut live = Vec::new();
    for (step, path) in journals {
        let committed = state.as_ref().is_some_and(|s| s.step >= step);
        if committed {
            fs::remove_file(&path).map_err(|e| std_io(&path, e))?;
            continue;
        }
        let bytes = fs::read(&path).map_err(|e| std_io(&path, e))?;
        let journal: Journal =
            serde_json::from_slice(&bytes).map_err(|e| PackageError::data(&path, e.to_string()))?;
        match finish(dir, &journal, CommitStage::Done) {
            Ok(()) => {
                live.extend(journal.moves.iter().map(|m| m.temp.clone()));
                state = Some(journal.state);
            }
            Err(e) => match state.as_ref().filter(|s| after_commit(s, &journal)) {
                Some(old) => {
                    let _cannot_finish = e;
                    put_back(dir, &journal, old)?;
                    fs::remove_file(&path).map_err(|e| std_io(&path, e))?;
                }
                None => return Err(e),
            },
        }
    }
    remove_orphan_temps(dir, dir, &live)?;
    Ok(state)
}

/// Whether a journal is an optional step after commit, which the package may drop to stay on its last durable state.
fn after_commit(state: &State, journal: &Journal) -> bool {
    state.phase == crate::Phase::Committed && journal.state.phase == crate::Phase::Committed
}

fn remove_orphan_temps(root: &Path, folder: &Path, live: &[String]) -> Result<(), PackageError> {
    for entry in fs::read_dir(folder).map_err(|e| std_io(folder, e))? {
        let entry = entry.map_err(|e| std_io(folder, e))?;
        let path = entry.path();
        if entry.file_type().map_err(|e| std_io(&path, e))?.is_dir() {
            remove_orphan_temps(root, &path, live)?;
        } else if entry.file_name().to_string_lossy().contains(TEMP_MARK) {
            let relative = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .to_string();
            if !live.contains(&relative) {
                fs::remove_file(&path).map_err(|e| std_io(&path, e))?;
            }
        }
    }
    Ok(())
}

/// Pre-written at commit: the renames that deliver a version, and the state they end in.
pub(crate) const PUBLICATION: &str = "publication.json";
/// The publication journal, renamed to this once delivery starts, so a restart finishes it.
const PUBLISHING: &str = "publication.started.json";
/// Pre-written at commit: the state.json that delivery renames into place.
pub(crate) const NEXT_STATE: &str = "publication-state.json";
/// Pre-written at commit: spare space that only delivery's clean-up releases.
pub(crate) const RESERVE: &str = "reserve.bin";

/// publication.json: each rename that delivers the version, in order.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Publication {
    pub(crate) schema: u32,
    pub(crate) moves: Vec<(String, String)>,
}

pub(crate) fn state_bytes(state: &State) -> Vec<u8> {
    serde_json::to_vec_pretty(state).unwrap_or_default()
}

/// Delivers by renames only, so a full disk can't stop it; anything short of Done stands in for a crash.
pub(crate) fn publish_until(dir: &Path, stop_after: CommitStage) -> Result<(), PackageError> {
    let started = dir.join(PUBLISHING);
    if dir.join(PUBLICATION).exists() {
        fs::rename(dir.join(PUBLICATION), &started).map_err(|e| std_io(&started, e))?;
        sync_folder(dir)?;
    }
    let bytes = fs::read(&started).map_err(|e| std_io(&started, e))?;
    let publication: Publication =
        serde_json::from_slice(&bytes).map_err(|e| PackageError::data(&started, e.to_string()))?;
    for (from, to) in &publication.moves {
        let (source, target) = (dir.join(from), dir.join(to));
        if source.exists() {
            fs::rename(&source, &target).map_err(|e| std_io(&target, e))?;
            if let Some(folder) = target.parent() {
                sync_folder(folder)?;
            }
            if stop_after == CommitStage::FirstFileRenamed {
                return Ok(());
            }
        } else if !target.exists() {
            return Err(PackageError::data(
                &target,
                "a delivery file is neither pending nor in place".to_string(),
            ));
        }
    }
    if stop_after == CommitStage::FilesRenamed {
        return Ok(());
    }
    let next = dir.join(NEXT_STATE);
    if next.exists() {
        fs::rename(&next, dir.join(STATE_FILE)).map_err(|e| std_io(&next, e))?;
        sync_folder(dir)?;
    }
    if stop_after == CommitStage::StateWritten {
        return Ok(());
    }
    release(dir, &started)
}

/// After the new state.json is durable: the reserve, the journal and every older pending version go.
fn release(dir: &Path, started: &Path) -> Result<(), PackageError> {
    for path in [dir.join(RESERVE), started.to_path_buf()] {
        match fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(std_io(&path, e)),
            _ => {}
        }
    }
    let delivered = dir.join("delivered");
    for entry in fs::read_dir(&delivered).map_err(|e| std_io(&delivered, e))? {
        let path = entry.map_err(|e| std_io(&delivered, e))?.path();
        if path.to_string_lossy().ends_with(".pending") {
            fs::remove_dir_all(&path).map_err(|e| std_io(&path, e))?;
        }
    }
    Ok(())
}

/// On open: a delivery that started finishes from its pre-written journal.
pub(crate) fn recover_publication(dir: &Path) -> Result<(), PackageError> {
    if dir.join(PUBLISHING).exists() {
        publish_until(dir, CommitStage::Done)?;
    }
    Ok(())
}

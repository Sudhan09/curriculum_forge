//! FileDesk: job files in each package's sessions/ folder, shared by the background job and the MCP server.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::staging::hash;
use crate::{AgentError, JobDesk, JobState, JobTicket, io_error};

/// The job files on disk; the engine posts and closes, the MCP server takes and submits.
#[derive(Clone, Debug)]
pub struct FileDesk {
    course_dir: PathBuf,
}

/// What next_job found for a window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taken {
    Job(JobTicket),
    Wait,
}

/// What submit_job made of a reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Submitted {
    Accepted,
    Refused(String),
    Stale,
    UnknownJob,
}

/// lease.json: which window took the job, with which tool, and when.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lease {
    window: String,
    tool: String,
    taken_unix: u64,
}

/// reply.json: the accepted reply and the hash of every output file copied into the job folder.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Accepted {
    reply: Value,
    files: BTreeMap<String, String>,
}

/// refusals.json: each refused reply's hash and the shape error it got.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Refusals {
    refused: Vec<(String, String)>,
}

const JOB: &str = "job.json";
const LEASE: &str = "lease.json";
const REPLY: &str = "reply.json";
const REFUSALS: &str = "refusals.json";
const CLOSED: &str = "closed.json";
const OUTPUT: &str = "output";

/// One job a window took, as its folder on the desk shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TakenJob {
    pub job_id: String,
    pub role: String,
    pub tool: String,
    pub taken_unix: u64,
    /// The job was answered, closed as stale, or refused twice, so its helper's usage can be read.
    pub ended: bool,
    pub handed_in_unix: Option<u64>,
}

/// Every job of a package that a window took, in job id order.
pub fn taken_jobs(course_dir: &Path, package: &str) -> Vec<TakenJob> {
    let sessions = course_dir.join("packages").join(package).join("sessions");
    let mut found: Vec<TakenJob> = fs::read_dir(&sessions)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let folder = entry.path();
            let ticket: JobTicket = read_json(&folder.join(JOB))?;
            let lease: Lease = read_json(&folder.join(LEASE))?;
            Some(TakenJob {
                job_id: ticket.job_id,
                role: ticket.role,
                tool: lease.tool,
                taken_unix: lease.taken_unix,
                ended: folder.join(REPLY).exists() || folder.join(CLOSED).exists(),
                handed_in_unix: fs::metadata(folder.join(REPLY))
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs()),
            })
        })
        .collect();
    found.sort_by(|a, b| a.job_id.cmp(&b.job_id));
    found
}

/// Each job's manifest.json for a package, by job id: what its helper was given.
/// A job folder, or a sessions folder, that can't be read is kept as empty bytes, which no manifest parses as.
pub fn session_manifests(course_dir: &Path, package: &str) -> BTreeMap<String, Vec<u8>> {
    let sessions = course_dir.join("packages").join(package).join("sessions");
    let entries = match fs::read_dir(&sessions) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return BTreeMap::new(),
        Err(_) => return BTreeMap::from([("sessions".to_string(), Vec::new())]),
    };
    entries
        .map(|entry| match entry {
            Ok(entry) => (
                entry.file_name().to_string_lossy().into_owned(),
                read_plain(&entry.path().join("manifest.json")).unwrap_or_default(),
            ),
            Err(_) => ("sessions".to_string(), Vec::new()),
        })
        .collect()
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), AgentError> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| io_error(path, e))?;
    files::write_atomic(path, &bytes).map_err(|e| io_error(path, e))
}

/// Holds one job's lock while it lives; every change to a job's files happens under it.
struct JobLock(File);

impl JobLock {
    fn take(folder: &Path) -> Result<JobLock, AgentError> {
        let path = folder.join(".lock");
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(|e| io_error(&path, e))?;
        file.lock().map_err(|e| io_error(&path, e))?;
        Ok(JobLock(file))
    }
}

impl Drop for JobLock {
    fn drop(&mut self) {
        let _unlocked = self.0.unlock();
    }
}

/// A package path a helper may write: relative, with no way out of the package.
fn safe_relative(path: &str) -> bool {
    !path.is_empty()
        && Path::new(path)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

impl FileDesk {
    /// The desk for one course's packages.
    pub fn new(course_dir: &Path) -> FileDesk {
        FileDesk {
            course_dir: course_dir.to_path_buf(),
        }
    }

    fn folder(&self, package: &str, job_id: &str) -> PathBuf {
        self.course_dir
            .join("packages")
            .join(package)
            .join("sessions")
            .join(job_id)
    }

    fn find(&self, job_id: &str) -> Option<PathBuf> {
        let packages = fs::read_dir(self.course_dir.join("packages")).ok()?;
        packages
            .flatten()
            .map(|p| p.path().join("sessions").join(job_id))
            .find(|folder| folder.join(JOB).is_file())
    }

    fn open_jobs(&self) -> Vec<(JobTicket, PathBuf)> {
        let mut jobs = Vec::new();
        let Ok(packages) = fs::read_dir(self.course_dir.join("packages")) else {
            return jobs;
        };
        for package in packages.flatten() {
            let Ok(sessions) = fs::read_dir(package.path().join("sessions")) else {
                continue;
            };
            for session in sessions.flatten() {
                let folder = session.path();
                if folder.join(CLOSED).exists() || folder.join(REPLY).exists() {
                    continue;
                }
                if let Some(ticket) = read_json::<JobTicket>(&folder.join(JOB)) {
                    jobs.push((ticket, folder));
                }
            }
        }
        jobs.sort_by(|a, b| (a.0.posted_unix, &a.0.job_id).cmp(&(b.0.posted_unix, &b.0.job_id)));
        jobs
    }

    /// Whether a job of this package is posted and no window has taken it.
    pub fn waiting_for_window(&self, package: &str) -> bool {
        self.open_jobs()
            .iter()
            .any(|(ticket, folder)| ticket.package == package && !folder.join(LEASE).exists())
    }

    /// The MCP side: gives this window the job it already holds, or leases it the oldest free one.
    pub fn take(&self, window: &str, tool: &str, now_unix: u64) -> Result<Taken, AgentError> {
        let jobs = self.open_jobs();
        for (ticket, folder) in &jobs {
            if read_json::<Lease>(&folder.join(LEASE)).is_some_and(|lease| lease.window == window) {
                return Ok(Taken::Job(ticket.clone()));
            }
        }
        for (ticket, folder) in jobs {
            let _lock = JobLock::take(&folder)?;
            if folder.join(LEASE).exists()
                || folder.join(CLOSED).exists()
                || folder.join(REPLY).exists()
            {
                continue;
            }
            let lease = Lease {
                window: window.to_string(),
                tool: tool.to_string(),
                taken_unix: now_unix,
            };
            write_json(&folder.join(LEASE), &lease)?;
            return Ok(Taken::Job(ticket));
        }
        Ok(Taken::Wait)
    }

    /// The MCP side: checks a reply's shape and its files, and keeps it with its output, or refuses it.
    pub fn submit(&self, job_id: &str, reply: &Value) -> Result<Submitted, AgentError> {
        let Some(folder) = self.find(job_id) else {
            return Ok(Submitted::UnknownJob);
        };
        let _lock = JobLock::take(&folder)?;
        if folder.join(CLOSED).exists() {
            return Ok(Submitted::Stale);
        }
        if let Some(accepted) = read_json::<Accepted>(&folder.join(REPLY)) {
            return Ok(if accepted.reply == *reply {
                Submitted::Accepted
            } else {
                Submitted::Stale
            });
        }
        let ticket: JobTicket =
            read_json(&folder.join(JOB)).ok_or_else(|| io_error(&folder, "job.json unreadable"))?;
        let reply_hash = hash(format!("{reply}\n{}", staged_files(&ticket)).as_bytes());
        let mut refusals: Refusals = read_json(&folder.join(REFUSALS)).unwrap_or_default();
        if let Some((_, error)) = refusals.refused.iter().find(|(h, _)| *h == reply_hash) {
            return Ok(Submitted::Refused(error.clone()));
        }
        match inputs_unchanged(&folder, &ticket).and_then(|()| collect_output(&ticket, reply)) {
            Ok(output) => {
                let mut hashes = BTreeMap::new();
                for (path, bytes) in &output {
                    let target = folder.join(OUTPUT).join(path);
                    if let Some(parent) = target.parent() {
                        fs::create_dir_all(parent).map_err(|e| io_error(parent, e))?;
                    }
                    files::write_atomic(&target, bytes).map_err(|e| io_error(&target, e))?;
                    hashes.insert(path.clone(), hash(bytes));
                }
                write_json(
                    &folder.join(REPLY),
                    &Accepted {
                        reply: reply.clone(),
                        files: hashes,
                    },
                )?;
                Ok(Submitted::Accepted)
            }
            Err(error) => {
                refusals.refused.push((reply_hash, error.clone()));
                write_json(&folder.join(REFUSALS), &refusals)?;
                if refusals.refused.len() >= 2 {
                    write_json(
                        &folder.join(CLOSED),
                        &serde_json::json!({ "why": "refused twice" }),
                    )?;
                }
                Ok(Submitted::Refused(error))
            }
        }
    }
}

/// A file's bytes, only when it is a plain file: never a link, a pipe or a device, which could hang or leave the folder.
/// It opens without following a link or waiting on a pipe, then checks and reads that same open file.
fn read_plain(path: &Path) -> Option<Vec<u8>> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// Every file in the job's staging folder with its hash, so a refusal is remembered only for the files it judged.
fn staged_files(ticket: &JobTicket) -> String {
    let mut found = Vec::new();
    let mut stack = vec![ticket.staging_folder.clone()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            let kind = fs::symlink_metadata(&path).map(|m| m.file_type());
            if kind.as_ref().is_ok_and(fs::FileType::is_dir) {
                stack.push(path);
            } else if let Some(bytes) = read_plain(&path) {
                found.push(format!("{} {}", path.display(), hash(&bytes)));
            } else {
                found.push(format!("{} not a plain file", path.display()));
            }
        }
    }
    found.sort();
    found.join("\n")
}

/// Every read-only input copy as the manifest posted with the job lists it, and nothing added.
fn inputs_unchanged(folder: &Path, ticket: &JobTicket) -> Result<(), String> {
    let manifest: crate::InputManifest =
        read_json(&folder.join("manifest.json")).ok_or("the job's manifest is unreadable")?;
    let inputs = ticket.staging_folder.join("inputs");
    let mut found = Vec::new();
    let mut stack = vec![inputs.clone()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_dir()) {
                stack.push(path);
            } else if let Ok(relative) = path.strip_prefix(&inputs) {
                found.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    for entry in &manifest.files {
        let now = read_plain(&inputs.join(&entry.path)).map(|b| hash(&b));
        if now.as_deref() != Some(entry.hash.as_str()) {
            return Err(format!(
                "the input copy inputs/{} changed; inputs are read-only, so put it back as it was",
                entry.path
            ));
        }
    }
    if let Some(extra) = found
        .iter()
        .find(|f| !manifest.files.iter().any(|e| e.path == **f))
    {
        return Err(format!("inputs/{extra} was added; write only under out/"));
    }
    Ok(())
}

/// The reply's shape: its role's reply type, whose files list names only files the helper wrote under out/.
fn collect_output(ticket: &JobTicket, reply: &Value) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let job = crate::AgentJob::from_role(&ticket.role)
        .ok_or_else(|| format!("forge posts no {} job", ticket.role))?;
    crate::reply::check(job, reply)?;
    let listed = reply
        .as_object()
        .and_then(|o| o.get("files"))
        .and_then(Value::as_array)
        .ok_or("the reply must be a JSON object with a files list")?;
    let mut output = BTreeMap::new();
    for item in listed {
        let path = item
            .as_str()
            .ok_or("every entry of files must be a package path")?;
        if !safe_relative(path) {
            return Err(format!("{path} is not a plain package path"));
        }
        if let Some(package_path) = path.strip_prefix("out/") {
            return Err(format!(
                "{path} names its out/ folder; list it as {package_path}, its package path"
            ));
        }
        let source = ticket.staging_folder.join("out").join(path);
        let bytes = read_plain(&source).ok_or_else(|| {
            format!("{path} is listed but not written under out/ as a plain file")
        })?;
        output.insert(path.to_string(), bytes);
    }
    Ok(output)
}

impl JobDesk for FileDesk {
    fn post(&self, ticket: &JobTicket) -> Result<(), AgentError> {
        let folder = self.folder(&ticket.package, &ticket.job_id);
        fs::create_dir_all(&folder).map_err(|e| io_error(&folder, e))?;
        for name in ["brief.md", "manifest.json"] {
            let from = ticket.staging_folder.join(name);
            fs::copy(&from, folder.join(name)).map_err(|e| io_error(&from, e))?;
        }
        write_json(&folder.join(JOB), ticket)
    }

    fn poll(&self, ticket: &JobTicket) -> Result<JobState, AgentError> {
        let folder = self.folder(&ticket.package, &ticket.job_id);
        if let Some(accepted) = read_json::<Accepted>(&folder.join(REPLY)) {
            let mut output = BTreeMap::new();
            for (path, expected) in &accepted.files {
                let file = folder.join(OUTPUT).join(path);
                let bytes = fs::read(&file).map_err(|e| io_error(&file, e))?;
                if hash(&bytes) != *expected {
                    return Err(io_error(
                        &file,
                        "the kept output no longer matches its hash",
                    ));
                }
                output.insert(path.clone(), bytes);
            }
            return Ok(JobState::Replied {
                reply: accepted.reply,
                files: output,
            });
        }
        if read_json::<Refusals>(&folder.join(REFUSALS)).is_some_and(|r| r.refused.len() >= 2) {
            return Ok(JobState::RefusedTwice);
        }
        if folder.join(CLOSED).exists() {
            return Ok(JobState::Closed);
        }
        Ok(match read_json::<Lease>(&folder.join(LEASE)) {
            Some(lease) => JobState::Taken {
                since_unix: lease.taken_unix,
            },
            None => JobState::Waiting,
        })
    }

    fn exists(&self, ticket: &JobTicket) -> Result<bool, AgentError> {
        Ok(self
            .folder(&ticket.package, &ticket.job_id)
            .join(JOB)
            .is_file())
    }

    fn close(&self, ticket: &JobTicket, why: &str) -> Result<JobState, AgentError> {
        let folder = self.folder(&ticket.package, &ticket.job_id);
        let lock = JobLock::take(&folder)?;
        if folder.join(REPLY).exists() {
            drop(lock);
            return self.poll(ticket);
        }
        write_json(&folder.join(CLOSED), &serde_json::json!({ "why": why }))?;
        Ok(JobState::Closed)
    }
}

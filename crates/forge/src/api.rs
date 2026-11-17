//! The internal API: the one list of operations that the MCP server and the command line both call.

use std::fmt;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use agents::{
    AgentSettings, Agents, FileDesk, JobTicket, KnownSource, LeakGuard, Submitted, Taken,
};
use course::{Course, CourseError, PackageId};
use engine::{Clock, Context, OnFirstUse, Outcome, SystemClock};
use files::{CourseLock, FilesError};
use package::{Package, PackageError, Phase, State};
use runs::{ContainerLab, Runs};
use serde::Serialize;
use serde_json::Value;

use crate::settings::{SettingError, Settings};

/// What the learner's AI tool sees about one package.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PackageStatus {
    pub package: String,
    pub phase: String,
    pub requested: bool,
    pub step: u64,
    pub version: u32,
    pub page: Option<PathBuf>,
    pub message: String,
    /// Whether the week's known usage is past its target: a flag, never a stop.
    pub over_usage_target: bool,
}

/// The roles that judge a package, which FORGE_JUDGE_AGENT's helper type takes.
const JUDGING_ROLES: [&str; 3] = ["review", "close", "second-review"];

/// What next_job gives a window: a job to run in a fresh helper, a wait, or nothing left to do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum NextJob {
    Job {
        #[serde(flatten)]
        ticket: JobTicket,
        helper_message: String,
        /// The helper type to start for this job, when the settings give judging jobs one.
        #[serde(skip_serializing_if = "Option::is_none")]
        helper_type: Option<String>,
    },
    Wait {
        seconds: u64,
        message: String,
    },
    Done {
        message: String,
    },
}

/// What the window does next after a next_job or submit_job result, so the loop keeps going in one turn.
pub fn next_call(result: &str) -> &'static str {
    match result {
        "job" => {
            "Give a fresh helper its helper_message, unchanged, hand the reply in with submit_job, then call next_job again in this same turn"
        }
        "wait" => "forge is running steps that need no model; call next_job again now",
        "accepted" => "Kept; call next_job again now, in this same turn",
        "refused" => {
            "Have the same helper fix its reply once, then hand it in again with submit_job"
        }
        "stale" => "This job was closed; drop the reply and call next_job again now",
        _ => "No package needs your AI tool now; the job loop is over",
    }
}

/// What the Stop hook tells a window that stopped while forge still had its jobs.
pub const STOP_REASON: &str = "Forge still has jobs for this window. Call next_job now, and keep running the forge skill's job loop until next_job returns done.";

/// What submit_job made of a reply.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SubmitResult {
    pub result: String,
    pub error: Option<String>,
    pub message: String,
}

/// An operation's error, with a stable code the AI tool can act on.
#[derive(Debug)]
pub enum ApiError {
    Setting(SettingError),
    Course(CourseError),
    Package(PackageError),
    Files(FilesError),
    Engine(engine::EngineError),
    Agent(agents::AgentError),
    UnknownJob(String),
    Unsupported(String),
}

impl ApiError {
    /// The stable error code.
    pub fn code(&self) -> &'static str {
        match self {
            ApiError::Setting(_) => "bad_setting",
            ApiError::Course(CourseError::UnknownPackage { .. }) => "unknown_package",
            ApiError::Course(CourseError::Data { .. }) => "course_data_error",
            ApiError::Package(_)
            | ApiError::Files(_)
            | ApiError::Engine(_)
            | ApiError::Agent(_) => "engine_failure",
            ApiError::UnknownJob(_) => "unknown_job",
            ApiError::Unsupported(_) => "not_supported",
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::Setting(e) => write!(f, "{e}"),
            ApiError::Course(e) => write!(f, "{e}"),
            ApiError::Package(e) => write!(f, "{e}"),
            ApiError::Files(e) => write!(f, "{e}"),
            ApiError::Engine(e) => write!(f, "{e}"),
            ApiError::Agent(e) => write!(f, "{e}"),
            ApiError::UnknownJob(id) => write!(f, "No job {id}; ask for the next one"),
            ApiError::Unsupported(what) => write!(f, "{what} comes in a later build"),
        }
    }
}

impl std::error::Error for ApiError {}

/// The operations, over the checked settings.
#[derive(Clone, Debug)]
pub struct Api {
    settings: Settings,
}

/// The leak scan for a proof course: its accepted weeks, and the design text every job may share.
fn leak_guard(proof: bool, private_dir: Option<PathBuf>, design: &Path) -> LeakGuard {
    if !proof {
        return LeakGuard::off();
    }
    let mut known = Vec::new();
    for entry in fs::read_dir(design).into_iter().flatten().flatten() {
        if entry.file_name() == "prior" {
            for week in fs::read_dir(entry.path()).into_iter().flatten().flatten() {
                let root = week.path();
                let name = root
                    .is_dir()
                    .then(|| week.file_name().to_string_lossy().to_string());
                known.push(KnownSource { week: name, root });
            }
        } else {
            known.push(KnownSource {
                week: None,
                root: entry.path(),
            });
        }
    }
    LeakGuard::proof(private_dir, known)
}

fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Preparing => "preparing",
        Phase::Paused => "paused",
        Phase::Ready => "ready",
        Phase::Committed => "committed",
        Phase::Delivered => "delivered",
    }
}

impl Api {
    /// The API over settings already checked at startup.
    pub fn new(settings: Settings) -> Api {
        Api { settings }
    }

    /// The checked settings.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Loads the course a call names, or FORGE_COURSE_DIR.
    pub fn course(&self, course: Option<&Path>) -> Result<Course, ApiError> {
        let dir = self
            .settings
            .course_dir(course)
            .map_err(ApiError::Setting)?;
        Course::open(&dir).map_err(ApiError::Course)
    }

    /// Leaves the request and starts the background job unless one runs, returning at once; repeating it changes nothing.
    pub fn start_package(
        &self,
        course: Option<&Path>,
        package: &str,
        remake: bool,
    ) -> Result<PackageStatus, ApiError> {
        if remake {
            return Err(ApiError::Unsupported("remake".to_string()));
        }
        let course = self.course(course)?;
        let id = PackageId::parse(&course, package).map_err(ApiError::Course)?;
        Package::ask(&course, &id).map_err(ApiError::Package)?;
        let free = match CourseLock::take(course.dir()) {
            Ok(lock) => {
                drop(lock);
                true
            }
            Err(FilesError::Locked { .. }) => false,
            Err(e) => return Err(ApiError::Files(e)),
        };
        if free {
            spawn_job(course.dir(), &id)?;
        }
        self.package_status(Some(course.dir()), package)
    }

    /// Reads a package's status from its state.json, without the lock and without changing anything.
    pub fn package_status(
        &self,
        course: Option<&Path>,
        package: &str,
    ) -> Result<PackageStatus, ApiError> {
        let course = self.course(course)?;
        let id = PackageId::parse(&course, package).map_err(ApiError::Course)?;
        let folder = course.dir().join("packages").join(id.as_str());
        let state: Option<State> = fs::read(folder.join("state.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok());
        let (phase, requested, step, version) = state
            .map_or((Phase::Preparing, false, 0, 0), |s| {
                (s.phase, s.requested, s.step, s.version)
            });
        let requested = requested || Package::asked(&course, &id);
        let page = (phase == Phase::Delivered)
            .then(|| folder.join(format!("delivered/v{version}/page.html")));
        let message = match phase {
            Phase::Delivered => format!("{package} is delivered; open its page"),
            Phase::Ready if !requested => {
                format!("{package} is ready; start it to have it delivered")
            }
            Phase::Preparing
                if requested && FileDesk::new(course.dir()).waiting_for_window(id.as_str()) =>
            {
                format!(
                    "{package} is preparing; waiting for your AI tool. Open it and say continue"
                )
            }
            _ if requested => {
                format!("{package} is being made; keep your AI tool open so it can take its jobs")
            }
            _ => format!("{package} has not been started"),
        };
        let tokens: u64 = fs::read(folder.join("usage.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<package::UsageLedger>(&b).ok())
            .map(|ledger| {
                ledger
                    .entries
                    .iter()
                    .map(|e| e.input_tokens + e.cached_input_tokens + e.output_tokens)
                    .sum()
            })
            .unwrap_or_default();
        let over_usage_target = tokens > package::USAGE_TARGET_TOKENS;
        let message = if over_usage_target {
            format!("{message}. This week is past its usage target")
        } else {
            message
        };
        Ok(PackageStatus {
            package: id.to_string(),
            phase: phase_name(phase).to_string(),
            requested,
            step,
            version,
            page,
            message,
            over_usage_target,
        })
    }

    /// Whether any package the learner asked for is still unfinished, so a job may still come.
    fn work_left(&self, course: &Course) -> bool {
        !Package::waiting(course).is_empty()
            || course.curriculum().iter().any(|entry| {
                let file = course
                    .dir()
                    .join("packages")
                    .join(&entry.id)
                    .join("state.json");
                fs::read(file)
                    .ok()
                    .and_then(|b| serde_json::from_slice::<State>(&b).ok())
                    .is_some_and(|s| s.requested && s.phase != Phase::Delivered)
            })
    }

    /// Why a window's Stop hook should keep it going, once per move of a package still being made; None lets it stop.
    pub fn stop_check(
        &self,
        course: Option<&Path>,
        window: &str,
    ) -> Result<Option<String>, ApiError> {
        let course = self.course(course)?;
        let mut mark = String::new();
        for id in Package::waiting(&course) {
            mark.push_str(&format!("{id}:asked;"));
        }
        for entry in course.curriculum() {
            let folder = course.dir().join("packages").join(&entry.id);
            let Some(state) = fs::read(folder.join("state.json"))
                .ok()
                .and_then(|b| serde_json::from_slice::<State>(&b).ok())
                .filter(|s| s.requested && ![Phase::Paused, Phase::Delivered].contains(&s.phase))
            else {
                continue;
            };
            let jobs = fs::read_dir(folder.join("sessions")).map_or(0, Iterator::count);
            let work = state.step - state.usage_steps;
            mark.push_str(&format!("{}:{work}:{jobs};", entry.id));
        }
        let folder = self.settings.desk_dir.join(".forge-stop-checks");
        let key = format!("{}\n{window}", course.dir().display());
        let memory = folder.join(files::hash_bytes(key.as_bytes()).to_string());
        let regular =
            |path: &Path| fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_file());
        let last = regular(&memory)
            .then(|| fs::read_to_string(&memory).ok())
            .flatten();
        if mark.is_empty() || last.as_deref() == Some(mark.as_str()) {
            return Ok(None);
        }
        let io = |e: std::io::Error| {
            ApiError::Files(FilesError::Io {
                path: folder.clone(),
                source: e,
            })
        };
        fs::create_dir_all(&folder).map_err(io)?;
        if !fs::symlink_metadata(&folder)
            .map_err(io)?
            .file_type()
            .is_dir()
        {
            return Ok(None);
        }
        files::write_atomic(&memory, mark.as_bytes()).map_err(ApiError::Files)?;
        Ok(Some(STOP_REASON.to_string()))
    }

    /// Leases this window the oldest open job, waiting up to 50 seconds; wait, never done, while work is left.
    pub fn next_job(
        &self,
        course: Option<&Path>,
        window: &str,
        tool: &str,
    ) -> Result<NextJob, ApiError> {
        let course = self.course(course)?;
        let desk = FileDesk::new(course.dir());
        let started = std::time::Instant::now();
        loop {
            let now = SystemClock.now_unix();
            if let Taken::Job(ticket) = desk.take(window, tool, now).map_err(ApiError::Agent)? {
                tracing::info!(
                    event = "job_taken",
                    package = %ticket.package,
                    session = %ticket.job_id,
                    role = %ticket.role,
                    tool = if ["codex", "claude-code"].contains(&tool) { tool } else { "other" },
                );
                let judges = JUDGING_ROLES.contains(&ticket.role.as_str());
                return Ok(NextJob::Job {
                    helper_message: ticket.helper_message(),
                    helper_type: self.settings.judge_agent.clone().filter(|_| judges),
                    ticket,
                });
            }
            if !self.work_left(&course) {
                return Ok(NextJob::Done {
                    message: next_call("done").to_string(),
                });
            }
            if started.elapsed() >= Duration::from_secs(50) {
                return Ok(NextJob::Wait {
                    seconds: 5,
                    message: next_call("wait").to_string(),
                });
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    }

    /// Hands in a job's reply; the same reply again returns the first result.
    pub fn submit_job(
        &self,
        course: Option<&Path>,
        job_id: &str,
        reply: &Value,
    ) -> Result<SubmitResult, ApiError> {
        let course = self.course(course)?;
        let result = FileDesk::new(course.dir())
            .submit(job_id, reply)
            .map_err(ApiError::Agent)?;
        let (result, error, message) = match result {
            Submitted::Accepted => ("accepted", None, next_call("accepted").to_string()),
            Submitted::Refused(why) => (
                {
                    tracing::warn!(
                        event = "reply_refused",
                        session = job_id,
                        error_hash = %files::FileHash::of(why.as_bytes()),
                        error_bytes = why.len(),
                    );
                    "refused"
                },
                Some(why),
                next_call("refused").to_string(),
            ),
            Submitted::Stale => ("stale", None, next_call("stale").to_string()),
            Submitted::UnknownJob => return Err(ApiError::UnknownJob(job_id.to_string())),
        };
        Ok(SubmitResult {
            result: result.to_string(),
            error,
            message,
        })
    }

    /// The background job: runs the package's loop under the course lock, then any package whose start request waits.
    pub fn run_job(&self, course: Option<&Path>, package: &str) -> Result<Outcome, ApiError> {
        let course = self.course(course)?;
        let id = PackageId::parse(&course, package).map_err(ApiError::Course)?;
        let desk_course = course.dir().to_path_buf();
        let agent_settings = AgentSettings {
            desk_dir: self.settings.desk_dir.clone(),
            job_minutes: self.settings.job_minutes,
            poll_every: Duration::from_secs(2),
        };
        let (proof, private_dir) = (course.settings().proof, self.settings.private_dir.clone());
        let agents = OnFirstUse::new(move || {
            let guard = leak_guard(proof, private_dir.clone(), &desk_course.join("design"));
            Ok(
                Agents::new(FileDesk::new(&desk_course), agent_settings.clone())
                    .with_leak_guard(guard),
            )
        });
        let tool = self.settings.container_tool.clone();
        let runs = OnFirstUse::new(move || {
            ContainerLab::detect(&tool)
                .map(Runs::new)
                .map_err(|e| e.to_string())
        });
        let ctx = Context {
            course: &course,
            agents: &agents,
            runs: &runs,
            clock: &SystemClock,
            tailor_minutes: self.settings.tailor_minutes,
        };
        let mut current = id;
        let mut last = None;
        loop {
            let lock = match (CourseLock::take(course.dir()), last) {
                (Ok(lock), _) => lock,
                (Err(FilesError::Locked { .. }), Some(outcome)) => return Ok(outcome),
                (Err(e), _) => return Err(ApiError::Files(e)),
            };
            let outcome = engine::run_package(&ctx, &current).map_err(ApiError::Engine)?;
            drop(lock);
            match Package::waiting(&course).into_iter().next() {
                Some(next) => current = next,
                None => return Ok(outcome),
            }
            last = Some(outcome);
        }
    }
}

/// Starts `forge job` for the package as its own process, detached from the caller.
fn spawn_job(course: &Path, id: &PackageId) -> Result<(), ApiError> {
    let exe = std::env::current_exe().map_err(|e| {
        ApiError::Files(FilesError::Io {
            path: PathBuf::from("forge"),
            source: e,
        })
    })?;
    let folder = course.join("packages").join(id.as_str());
    let log = folder.join("job.stderr.log");
    let stderr = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)
        .map_err(|e| {
            ApiError::Files(FilesError::Io {
                path: log.clone(),
                source: e,
            })
        })?;
    let mut child = Command::new(exe)
        .arg("job")
        .arg("--course")
        .arg(course)
        .arg("--package")
        .arg(id.as_str())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(stderr)
        .spawn()
        .map_err(|e| {
            ApiError::Files(FilesError::Io {
                path: course.to_path_buf(),
                source: e,
            })
        })?;
    std::thread::spawn(move || {
        let _ended = child.wait();
    });
    Ok(())
}

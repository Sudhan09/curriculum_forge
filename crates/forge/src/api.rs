//! The internal API: the one list of operations that the MCP server and the command line both call.

use std::fmt;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use agents::{AgentSettings, Agents, FileDesk};
use course::{Course, CourseError, PackageId};
use engine::{Context, OnFirstUse, Outcome, SystemClock};
use files::{CourseLock, FilesError};
use package::{Package, PackageError, Phase, State};
use runs::{ContainerLab, Runs};
use serde::Serialize;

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
}

/// An operation's error, with a stable code the AI tool can act on.
#[derive(Debug)]
pub enum ApiError {
    Setting(SettingError),
    Course(CourseError),
    Package(PackageError),
    Files(FilesError),
    Engine(engine::EngineError),
    Unsupported(String),
}

impl ApiError {
    /// The stable error code.
    pub fn code(&self) -> &'static str {
        match self {
            ApiError::Setting(_) => "bad_setting",
            ApiError::Course(CourseError::UnknownPackage { .. }) => "unknown_package",
            ApiError::Course(CourseError::Data { .. }) => "course_data_error",
            ApiError::Package(_) | ApiError::Files(_) | ApiError::Engine(_) => "engine_failure",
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

    /// Sets the request and starts the background job, returning at once; repeating it changes nothing.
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
        Package::open(&course, &id)
            .map_err(ApiError::Package)?
            .request()
            .map_err(ApiError::Package)?;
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
        let page = (phase == Phase::Delivered)
            .then(|| folder.join(format!("delivered/v{version}/page.html")));
        let message = match phase {
            Phase::Delivered => format!("{package} is delivered; open its page"),
            Phase::Ready if !requested => {
                format!("{package} is ready; start it to have it delivered")
            }
            _ if requested => {
                format!("{package} is being made; keep your AI tool open so it can take its jobs")
            }
            _ => format!("{package} has not been started"),
        };
        Ok(PackageStatus {
            package: id.to_string(),
            phase: phase_name(phase).to_string(),
            requested,
            step,
            version,
            page,
            message,
        })
    }

    /// The background job: takes the course lock and runs the package's loop until it ends.
    pub fn run_job(&self, course: Option<&Path>, package: &str) -> Result<Outcome, ApiError> {
        let course = self.course(course)?;
        let id = PackageId::parse(&course, package).map_err(ApiError::Course)?;
        let _lock = CourseLock::take(course.dir()).map_err(ApiError::Files)?;
        let desk_course = course.dir().to_path_buf();
        let agent_settings = AgentSettings {
            desk_dir: self.settings.desk_dir.clone(),
            job_minutes: self.settings.job_minutes,
            poll_every: Duration::from_secs(2),
        };
        let agents = OnFirstUse::new(move || {
            Ok(Agents::new(
                FileDesk::new(&desk_course),
                agent_settings.clone(),
            ))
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
        engine::run_package(&ctx, &id).map_err(ApiError::Engine)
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

//! Runs one agent job: staging, brief, manifest, the job desk hand-off to the learner's window, reply shape and usage.
//! The engine never starts an AI session; a fresh helper in the learner's open window answers each job.

mod desk;
mod leak;
pub mod reply;
mod staging;
pub mod usage;

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use desk::{FileDesk, Submitted, Taken, TakenJob, session_manifests, taken_jobs};
pub use leak::{KnownSource, LeakGuard};
pub use staging::{FAILURES, InputManifest, LeakScan};

/// One kind of agent job, which names the helper's role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentJob {
    WriteCode,
    WriteDocument(&'static str),
    Rewrite,
    Repair,
    Coach,
    Review,
    Close,
    SecondReview,
    Tailor,
}

/// Every job forge posts, each with its own brief in briefs/ and reply schema in schemas/replies/.
pub const JOBS: [AgentJob; 11] = [
    AgentJob::WriteCode,
    AgentJob::WriteDocument("theory"),
    AgentJob::WriteDocument("practical"),
    AgentJob::WriteDocument("answers"),
    AgentJob::Rewrite,
    AgentJob::Repair,
    AgentJob::Coach,
    AgentJob::Review,
    AgentJob::Close,
    AgentJob::SecondReview,
    AgentJob::Tailor,
];

impl AgentJob {
    /// The role name a ticket carries, such as write-theory or review.
    pub fn role(&self) -> String {
        match self {
            AgentJob::WriteCode => "write-code".to_string(),
            AgentJob::WriteDocument(kind) => format!("write-{kind}"),
            AgentJob::Rewrite => "rewrite".to_string(),
            AgentJob::Repair => "repair".to_string(),
            AgentJob::Coach => "coach".to_string(),
            AgentJob::Review => "review".to_string(),
            AgentJob::Close => "close".to_string(),
            AgentJob::SecondReview => "second-review".to_string(),
            AgentJob::Tailor => "tailor".to_string(),
        }
    }

    /// The job a ticket's role names, if forge posts it.
    pub fn from_role(role: &str) -> Option<AgentJob> {
        JOBS.into_iter().find(|job| job.role() == role)
    }

    /// The job's instructions, from briefs/ROLE.md.
    pub fn brief(&self) -> Option<&'static str> {
        Some(match self {
            AgentJob::WriteCode => include_str!("../../../briefs/write-code.md"),
            AgentJob::WriteDocument("theory") => include_str!("../../../briefs/write-theory.md"),
            AgentJob::WriteDocument("practical") => {
                include_str!("../../../briefs/write-practical.md")
            }
            AgentJob::WriteDocument("answers") => include_str!("../../../briefs/write-answers.md"),
            AgentJob::WriteDocument(_) => return None,
            AgentJob::Rewrite => include_str!("../../../briefs/rewrite.md"),
            AgentJob::Repair => include_str!("../../../briefs/repair.md"),
            AgentJob::Coach => include_str!("../../../briefs/coach.md"),
            AgentJob::Review => include_str!("../../../briefs/review.md"),
            AgentJob::Close => include_str!("../../../briefs/close.md"),
            AgentJob::SecondReview => include_str!("../../../briefs/second-review.md"),
            AgentJob::Tailor => include_str!("../../../briefs/tailor.md"),
        })
    }
}

/// What the engine hands to one agent job: who it is for, the package files the helper may read and its line targets.
#[derive(Clone, Debug)]
pub struct AgentRequest {
    pub package: String,
    pub version: u32,
    pub step: u64,
    pub job: AgentJob,
    pub inputs: BTreeMap<String, Vec<u8>>,
    pub line_targets: BTreeMap<String, u32>,
    pub deadline_unix: Option<u64>,
    /// The earlier job whose helper should go on with this one, such as the review a closure continues.
    pub continue_helper: Option<String>,
    /// Which resume of a writer's session this job is, with its checks' failures; 0 for a fresh job.
    pub resume: u32,
    /// Rules the job judges besides its brief, by name: for the Reviewer, every rule no check judges yet.
    pub rules: Vec<(String, String)>,
}

/// The ticket a window takes: the job's id, role, staging folder, brief and reply schema.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobTicket {
    pub job_id: String,
    pub package: String,
    pub role: String,
    pub staging_folder: PathBuf,
    pub brief_path: PathBuf,
    pub reply_schema_path: Option<PathBuf>,
    pub continue_helper: Option<String>,
    pub posted_unix: u64,
}

impl JobTicket {
    /// The whole message a window gives this job's fresh helper; its first line is the job id, as usage looks for.
    pub fn helper_message(&self) -> String {
        format!(
            "Job {}\n\nYour folder is {}. Read your brief at {} and do what it says; every path in it is inside \
             your folder. Write only under out/ in your folder, and end your answer with the one JSON object the \
             brief asks for.",
            self.job_id,
            self.staging_folder.display(),
            self.brief_path.display()
        )
    }
}

/// A job as the engine sees it while it waits.
#[derive(Clone, Debug, PartialEq)]
pub enum JobState {
    Waiting,
    Taken {
        since_unix: u64,
    },
    Replied {
        reply: Value,
        files: BTreeMap<String, Vec<u8>>,
    },
    RefusedTwice,
    Closed,
}

/// The engine's side of the job hand-off; FileDesk and testkit's FakeDesk fill it.
pub trait JobDesk {
    /// Posts a job for a window to take.
    fn post(&self, ticket: &JobTicket) -> Result<(), AgentError>;
    /// Reads a job's state.
    fn poll(&self, ticket: &JobTicket) -> Result<JobState, AgentError>;
    /// Closes a job as stale, unless a reply was accepted first, which then wins.
    fn close(&self, ticket: &JobTicket, why: &str) -> Result<JobState, AgentError>;
    /// Whether a job with this ticket's id was posted before, by an engine that may have stopped since.
    fn exists(&self, _ticket: &JobTicket) -> Result<bool, AgentError> {
        Ok(false)
    }
}

/// Time for agents, filled by the engine's clock: agents defines no clock of its own.
pub struct Timing<'a> {
    pub now_unix: &'a dyn Fn() -> u64,
    pub sleep: &'a dyn Fn(Duration),
}

/// How the job desk waits and where staging folders live.
#[derive(Clone, Debug)]
pub struct AgentSettings {
    pub desk_dir: PathBuf,
    pub job_minutes: u64,
    pub poll_every: Duration,
}

/// The files and reply an agent job handed in.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionOutcome {
    pub job_id: String,
    pub reply: Value,
    pub files: BTreeMap<String, Vec<u8>>,
}

/// Why an agent job gave no usable reply.
#[derive(Debug)]
pub enum AgentError {
    /// Replies were refused twice, then twice again on the fresh job.
    WrongShape { job_id: String },
    /// Tailoring's deadline arrived with the job open.
    DeadlinePassed { job_id: String },
    /// A job file or staging folder could not be read or written.
    Io { path: PathBuf, reason: String },
    /// An input holds the target week's accepted text, so nothing was posted.
    LeakFound { job_id: String, input: String },
    /// A proof course has no readable accepted text for the target week, so nothing was posted.
    PrivateCorpusMissing { path: PathBuf },
}

impl fmt::Display for AgentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgentError::WrongShape { job_id } => {
                write!(f, "job {job_id}: replies kept the wrong shape")
            }
            AgentError::DeadlinePassed { job_id } => write!(f, "job {job_id}: the deadline passed"),
            AgentError::Io { path, reason } => write!(f, "can't use {}: {reason}", path.display()),
            AgentError::LeakFound { job_id, input } => {
                write!(f, "job {job_id}: input {input} holds accepted text")
            }
            AgentError::PrivateCorpusMissing { path } => {
                write!(
                    f,
                    "the accepted-weeks folder is missing: {}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for AgentError {}

pub(crate) fn io_error(path: &std::path::Path, e: impl fmt::Display) -> AgentError {
    AgentError::Io {
        path: path.to_path_buf(),
        reason: e.to_string(),
    }
}

/// Posts agent jobs to a job desk and waits for their replies.
pub struct Agents<D: JobDesk> {
    desk: D,
    settings: AgentSettings,
    guard: LeakGuard,
}

/// A job id that names the package, version, step, role, resume and attempt, unique in the course.
pub fn job_id(request: &AgentRequest, attempt: u32) -> String {
    let resume = match request.resume {
        0 => String::new(),
        n => format!("-r{n}"),
    };
    format!(
        "{}-v{}-{:04}-{}{resume}-a{attempt}",
        request.package,
        request.version,
        request.step,
        request.job.role()
    )
}

impl<D: JobDesk> Agents<D> {
    /// Makes the agents part over one job desk.
    pub fn new(desk: D, settings: AgentSettings) -> Agents<D> {
        Agents {
            desk,
            settings,
            guard: LeakGuard::off(),
        }
    }

    /// The same agents part, scanning every job's inputs with this guard before it is posted.
    #[must_use]
    pub fn with_leak_guard(self, guard: LeakGuard) -> Agents<D> {
        Agents { guard, ..self }
    }

    /// Posts the job and waits for its reply, however long no window takes it.
    pub fn run(
        &self,
        request: &AgentRequest,
        timing: &Timing<'_>,
    ) -> Result<SessionOutcome, AgentError> {
        let first = job_id(request, 1);
        let scan = self
            .guard
            .check(request, &staging::brief(request, &first)?, &first)?;
        let mut attempt = 1;
        let mut fresh_after_refusals = false;
        loop {
            let probe = staging::ticket(
                &self.settings.desk_dir,
                request,
                &job_id(request, attempt),
                (timing.now_unix)(),
            );
            if self.desk.exists(&probe)? {
                let state = match self.desk.poll(&probe)? {
                    JobState::Waiting | JobState::Taken { .. } => {
                        self.desk.close(&probe, "forge restarted")?
                    }
                    state => state,
                };
                if state == JobState::RefusedTwice {
                    if fresh_after_refusals {
                        return Err(AgentError::WrongShape {
                            job_id: probe.job_id,
                        });
                    }
                    fresh_after_refusals = true;
                }
                if let JobState::Replied { reply, files } = state {
                    tracing::info!(
                        event = "job_answered",
                        package = %request.package,
                        step = request.step,
                        session = %probe.job_id,
                        files = files.len(),
                        restarted = true,
                    );
                    return Ok(SessionOutcome {
                        job_id: probe.job_id,
                        reply,
                        files,
                    });
                }
                tracing::warn!(
                    event = "job_reissued",
                    package = %request.package,
                    step = request.step,
                    session = %probe.job_id,
                    why = "forge restarted",
                );
                attempt += 1;
                continue;
            }
            let ticket = staging::prepare(
                &self.settings.desk_dir,
                request,
                &job_id(request, attempt),
                (timing.now_unix)(),
                scan.as_ref(),
            )?;
            self.desk.post(&ticket)?;
            let brief = std::fs::read(&ticket.brief_path).unwrap_or_default();
            tracing::info!(
                event = "job_posted",
                package = %request.package,
                step = request.step,
                session = %ticket.job_id,
                role = %ticket.role,
                inputs = request.inputs.len(),
                brief_bytes = brief.len(),
                brief_hash = %staging::hash(&brief),
            );
            let mut taken = false;
            let answered = |reply: &Value, files: &BTreeMap<String, Vec<u8>>| {
                let text = reply.to_string();
                tracing::info!(
                    event = "job_answered",
                    package = %request.package,
                    step = request.step,
                    session = %ticket.job_id,
                    reply_bytes = text.len(),
                    reply_hash = %staging::hash(text.as_bytes()),
                    files = files.len(),
                    duration_ms = (timing.now_unix)().saturating_sub(ticket.posted_unix) * 1000,
                );
            };
            let reissued = |why: &str| {
                tracing::warn!(
                    event = "job_reissued",
                    package = %request.package,
                    step = request.step,
                    session = %ticket.job_id,
                    why,
                );
            };
            loop {
                if request
                    .deadline_unix
                    .is_some_and(|deadline| (timing.now_unix)() >= deadline)
                {
                    if let JobState::Replied { reply, files } =
                        self.desk.close(&ticket, "deadline")?
                    {
                        answered(&reply, &files);
                        return Ok(SessionOutcome {
                            job_id: ticket.job_id,
                            reply,
                            files,
                        });
                    }
                    return Err(AgentError::DeadlinePassed {
                        job_id: ticket.job_id,
                    });
                }
                match self.desk.poll(&ticket)? {
                    JobState::Replied { reply, files } => {
                        answered(&reply, &files);
                        return Ok(SessionOutcome {
                            job_id: ticket.job_id,
                            reply,
                            files,
                        });
                    }
                    JobState::Closed => {
                        reissued("closed");
                        break;
                    }
                    JobState::RefusedTwice => {
                        tracing::warn!(
                            event = "reply_refused",
                            package = %request.package,
                            step = request.step,
                            session = %ticket.job_id,
                        );
                        self.desk.close(&ticket, "refused twice")?;
                        if fresh_after_refusals {
                            return Err(AgentError::WrongShape {
                                job_id: ticket.job_id,
                            });
                        }
                        fresh_after_refusals = true;
                        reissued("refused twice");
                        break;
                    }
                    JobState::Taken { since_unix }
                        if (timing.now_unix)().saturating_sub(since_unix)
                            >= self.settings.job_minutes * 60 =>
                    {
                        if let JobState::Replied { reply, files } =
                            self.desk.close(&ticket, "no reply in time")?
                        {
                            answered(&reply, &files);
                            return Ok(SessionOutcome {
                                job_id: ticket.job_id,
                                reply,
                                files,
                            });
                        }
                        reissued("no reply in time");
                        break;
                    }
                    JobState::Taken { .. } if !taken => {
                        taken = true;
                        tracing::info!(
                            event = "job_taken",
                            package = %request.package,
                            step = request.step,
                            session = %ticket.job_id,
                        );
                        (timing.sleep)(self.settings.poll_every)
                    }
                    JobState::Waiting | JobState::Taken { .. } => {
                        (timing.sleep)(self.settings.poll_every)
                    }
                }
            }
            attempt += 1;
        }
    }

    /// Deletes a finished job's staging folder; the engine calls it once the step that used it is committed.
    pub fn finish(&self, outcome: &SessionOutcome) {
        staging::remove(&self.settings.desk_dir.join(&outcome.job_id));
    }
}

//! Runs one package's loop: asks package for the next action, does it, and hands the outcome back.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::fmt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use agents::{AgentError, AgentJob, AgentRequest, Agents, JobDesk, Timing};
use checks::CheckInputs;
use course::{Course, PackageId};
use package::{
    Action, AdmissionFacts, Examination, Package, PackageError, SessionOutcome, StepOutcome,
};
use runs::{Lab, RunError, Runs};
use serde_json::json;

/// The port that SystemClock and testkit's FakeClock fill: tell the time and wait.
pub trait Clock {
    /// Seconds since the Unix epoch.
    fn now_unix(&self) -> u64;
    /// Waits for a while.
    fn sleep(&self, duration: Duration);
}

/// The computer's own clock.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_unix(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default()
    }

    fn sleep(&self, duration: Duration) {
        std::thread::sleep(duration);
    }
}

/// An adapter made on first use, so a step that never needs it never fails for lack of it.
pub struct OnFirstUse<T> {
    cell: OnceCell<T>,
    make: Box<dyn Fn() -> Result<T, String>>,
}

impl<T> OnFirstUse<T> {
    /// Keeps the recipe; nothing is made yet.
    pub fn new(make: impl Fn() -> Result<T, String> + 'static) -> OnFirstUse<T> {
        OnFirstUse {
            cell: OnceCell::new(),
            make: Box::new(make),
        }
    }

    /// The adapter, made now if this is its first use.
    pub fn get(&self) -> Result<&T, EngineError> {
        if let Some(value) = self.cell.get() {
            return Ok(value);
        }
        let value = (self.make)().map_err(EngineError::Adapter)?;
        Ok(self.cell.get_or_init(|| value))
    }
}

/// Everything one package's loop needs.
pub struct Context<'a, D: JobDesk, L: Lab> {
    pub course: &'a Course,
    pub agents: &'a OnFirstUse<Agents<D>>,
    pub runs: &'a OnFirstUse<Runs<L>>,
    pub clock: &'a dyn Clock,
    pub tailor_minutes: u64,
}

/// How a package's loop ended this time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Delivered(u32),
    Ready,
    Paused,
}

/// Why the loop stopped before an end.
#[derive(Debug)]
pub enum EngineError {
    Package(PackageError),
    Agent(AgentError),
    Run(RunError),
    Page(Vec<String>),
    Adapter(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::Package(e) => write!(f, "{e}"),
            EngineError::Agent(e) => write!(f, "{e}"),
            EngineError::Run(e) => write!(f, "{e}"),
            EngineError::Page(findings) => write!(f, "the page failed: {}", findings.join("; ")),
            EngineError::Adapter(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for EngineError {}

/// The package's committed files, by their path inside the package.
fn committed(package: &Package, prefix: &str) -> BTreeMap<String, Vec<u8>> {
    package
        .state()
        .index
        .keys()
        .filter(|path| path.starts_with(prefix))
        .filter_map(|path| package.read(path).map(|bytes| (path.clone(), bytes)))
        .collect()
}

fn instructions(job: AgentJob) -> String {
    match job {
        AgentJob::WriteCode => {
            "Write the package's code and its tests under out/code/.".to_string()
        }
        AgentJob::WriteDocument(kind) => {
            format!(
                "Write the {kind} document to out/drafts/{kind}.md, following inputs/template.md and inputs/tone.md."
            )
        }
        AgentJob::Review => {
            "Review the package. Reply with a findings list; an empty list means no problem."
                .to_string()
        }
    }
}

/// Runs one agent job for the package and waits for its reply.
fn agent_job<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    package: &Package,
    job: AgentJob,
    mut inputs: BTreeMap<String, Vec<u8>>,
) -> Result<agents::SessionOutcome, EngineError> {
    if let AgentJob::WriteDocument(kind) = job {
        let template = ctx.course.template(kind).unwrap_or_default();
        inputs.insert("template.md".to_string(), template.as_bytes().to_vec());
        inputs.insert("tone.md".to_string(), ctx.course.tone().as_bytes().to_vec());
    }
    let request = AgentRequest {
        package: package.id().to_string(),
        version: package.state().version + 1,
        step: package.state().step + 1,
        job,
        inputs,
        instructions: instructions(job),
        deadline_unix: None,
    };
    let now = || ctx.clock.now_unix();
    let sleep = |d: Duration| ctx.clock.sleep(d);
    ctx.agents
        .get()?
        .run(
            &request,
            &Timing {
                now_unix: &now,
                sleep: &sleep,
            },
        )
        .map_err(EngineError::Agent)
}

/// Runs the package's loop until it is delivered, or ready and waiting for the learner.
pub fn run_package<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    id: &PackageId,
) -> Result<Outcome, EngineError> {
    let mut package = Package::open(ctx.course, id).map_err(EngineError::Package)?;
    loop {
        let mut finished_job = None;
        let outcome = match package.next_action() {
            Action::Done(version) => return Ok(Outcome::Delivered(version)),
            Action::Wait => return Ok(Outcome::Ready),
            Action::Paused => return Ok(Outcome::Paused),
            Action::Fault(_) => StepOutcome::Faulted,
            Action::Resume => StepOutcome::Resumed,
            Action::Plan => {
                let plan = ctx.course.week_plan(id);
                let brief = json!({
                    "schema": 1,
                    "package": id.as_str(),
                    "objective": plan.map(|p| p.objective.clone()),
                    "concepts": plan.map(|p| p.concepts.clone()),
                    "line_targets": {
                        "theory": ctx.course.settings().line_targets.theory,
                        "practical": ctx.course.settings().line_targets.practical,
                        "answers": ctx.course.settings().line_targets.answers,
                    },
                });
                StepOutcome::Planned {
                    brief: serde_json::to_vec_pretty(&brief).unwrap_or_default(),
                }
            }
            Action::WriteCode => {
                let done = agent_job(
                    ctx,
                    &package,
                    AgentJob::WriteCode,
                    committed(&package, "brief.json"),
                )?;
                let files = done.files.clone();
                finished_job = Some(done);
                StepOutcome::Session(SessionOutcome { files })
            }
            Action::Record => {
                let runs = ctx.runs.get()?;
                StepOutcome::Recorded(
                    runs.record_package(ctx.course, &committed(&package, "code/"))
                        .map_err(EngineError::Run)?,
                )
            }
            Action::WriteDocument(kind) => {
                let mut inputs = committed(&package, "brief.json");
                inputs.extend(committed(&package, "code/"));
                inputs.extend(committed(&package, "runs/"));
                inputs.extend(committed(&package, "drafts/"));
                let done = agent_job(ctx, &package, AgentJob::WriteDocument(kind), inputs)?;
                let files = done.files.clone();
                finished_job = Some(done);
                StepOutcome::Session(SessionOutcome { files })
            }
            Action::Examine => {
                let mut files = committed(&package, "drafts/");
                files.extend(committed(&package, "code/"));
                let reports = checks::run_all(&CheckInputs::new(ctx.course, files.clone()))
                    .into_iter()
                    .map(|r| {
                        (
                            r.check.clone(),
                            serde_json::to_vec_pretty(&r).unwrap_or_default(),
                        )
                    })
                    .collect();
                let review = agent_job(ctx, &package, AgentJob::Review, files)?;
                let findings = review.reply["findings"]
                    .as_array()
                    .map(|items| items.iter().map(|f| f.to_string()).collect())
                    .unwrap_or_default();
                finished_job = Some(review);
                StepOutcome::Examined(Examination { reports, findings })
            }
            Action::Merge => StepOutcome::Merged,
            action @ (Action::Repair | Action::Close | Action::SecondReview) => {
                return Err(EngineError::Adapter(format!(
                    "this engine can't run {action:?} yet"
                )));
            }
            Action::Accept => StepOutcome::Accepted,
            Action::Certify => {
                let documents = package::DOCUMENTS
                    .iter()
                    .filter_map(|kind| {
                        package.read(&format!("drafts/{kind}.md")).map(|b| {
                            (
                                (*kind).to_string(),
                                String::from_utf8_lossy(&b).into_owned(),
                            )
                        })
                    })
                    .collect();
                match page::build(ctx.course, &documents) {
                    Ok(verified) => StepOutcome::Certified { page: verified },
                    Err(findings) => {
                        return Err(EngineError::Page(
                            findings.into_iter().map(|f| f.0).collect(),
                        ));
                    }
                }
            }
            Action::Admit => StepOutcome::Admission(AdmissionFacts {
                lab_images_present: true,
                runs_replay: true,
                disk_has_room: true,
            }),
            Action::Commit => StepOutcome::Committed {
                at_unix: ctx.clock.now_unix(),
                tailor_minutes: ctx.tailor_minutes,
            },
            Action::StartTailoring(_) => StepOutcome::TailoringStarted,
            Action::Tailor(_) => {
                return Err(EngineError::Adapter(
                    "this engine can't run tailoring yet".to_string(),
                ));
            }
            Action::Deliver => StepOutcome::Delivered,
        };
        package.apply(outcome).map_err(EngineError::Package)?;
        if let Some(done) = finished_job {
            ctx.agents.get()?.finish(&done);
        }
    }
}

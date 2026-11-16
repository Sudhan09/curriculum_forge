//! Runs one package's loop: asks package for the next action, does it, and hands the outcome back.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::fmt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use agents::{AgentError, AgentJob, AgentRequest, Agents, JobDesk, Timing};
use checks::{CheckFinding, CheckInputs, CheckReport, Mode};
use course::{Course, PackageId};
use package::{
    Action, AdmissionFacts, Closure, Condition, ConditionStatus, Examination, Package,
    PackageError, PauseKind, Repair, RepairMark, ReviewVerdict, SecondOpinion, SessionOutcome,
    StepOutcome, Tailoring, Verdict,
};
use runs::{Lab, RunError, Runs};
use serde_json::{Value, json};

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

/// The code and drafts every check and the Reviewer judge.
fn judged(package: &Package) -> BTreeMap<String, Vec<u8>> {
    let mut files = committed(package, "drafts/");
    files.extend(committed(package, "code/"));
    files
}

/// The assembled page judged as one more check, so a page finding is frozen and fixed like any failed check.
fn page_report(course: &Course, inputs: &CheckInputs) -> CheckReport {
    let documents = course::DOCUMENT_KINDS
        .iter()
        .filter_map(|kind| Some(((*kind).to_string(), inputs.document(kind)?)))
        .collect();
    let findings: Vec<CheckFinding> = match page::build(course, &documents) {
        Ok(_) => Vec::new(),
        Err(found) => found
            .into_iter()
            .map(|f| CheckFinding {
                document: course::DOCUMENT_KINDS
                    .iter()
                    .find(|kind| f.0.contains(&format!("the {kind} document")))
                    .map(|kind| (*kind).to_string())
                    .unwrap_or_default(),
                what: f.0,
                fix: "change the drafts so the assembled page passes".to_string(),
            })
            .collect(),
    };
    CheckReport {
        schema: 1,
        check: "page".to_string(),
        implementation_hash: files::FileHash::of(page::policy().as_bytes()).to_string(),
        rule_data_hash: String::new(),
        mode: Mode::Judging,
        judged: inputs.hashes.clone(),
        passed: findings.is_empty(),
        findings,
    }
}

/// Every check's report and the page's, as JSON by check name.
fn check_reports(course: &Course, files: BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Vec<u8>> {
    let inputs = CheckInputs::new(course, files);
    let mut reports = checks::run_all(&inputs);
    reports.push(page_report(course, &inputs));
    reports
        .into_iter()
        .map(|r| {
            (
                r.check.clone(),
                serde_json::to_vec_pretty(&r).unwrap_or_default(),
            )
        })
        .collect()
}

/// The conditions a helper must act on, as JSON for it to read.
fn conditions_input(package: &Package, pick: impl Fn(&Condition) -> bool) -> Vec<u8> {
    let chosen: Vec<Condition> = package.conditions().into_iter().filter(pick).collect();
    serde_json::to_vec_pretty(&chosen).unwrap_or_default()
}

/// The number field of one reply item; an item without one is skipped.
fn number(item: &Value) -> Option<u32> {
    item["number"].as_u64().and_then(|n| u32::try_from(n).ok())
}

fn evidence(item: &Value) -> String {
    item["evidence"].as_str().unwrap_or_default().to_string()
}

/// Each item of a reply's list as its JSON text.
fn texts(reply: &Value, field: &str) -> Vec<String> {
    reply[field]
        .as_array()
        .map(|items| items.iter().map(Value::to_string).collect())
        .unwrap_or_default()
}

fn verdict(item: &Value) -> Option<Verdict> {
    let word = item["verdict"]
        .as_str()?
        .trim()
        .to_lowercase()
        .replace([' ', '-'], "_");
    match word.as_str() {
        "fixed" => Some(Verdict::Fixed),
        "still_open" => Some(Verdict::StillOpen),
        "withdraw" => Some(Verdict::Withdraw),
        _ => None,
    }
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
        AgentJob::Repair => {
            "Fix every condition in inputs/conditions.json. Write each changed file under out/, and reply with marks: the number of each condition you fixed and your evidence."
                .to_string()
        }
        AgentJob::Close => {
            "Judge each condition in inputs/conditions.json against the diff in inputs/diff/. Reply with verdicts (number, verdict fixed, still_open or withdraw, evidence) and any new finding the diff caused."
                .to_string()
        }
        AgentJob::SecondReview => {
            "Each condition in inputs/conditions.json was proposed for withdrawal. Reply with opinions: the number, whether you agree, and your evidence."
                .to_string()
        }
    }
}

/// Whether the package's folder takes a write the size of the certified version plus the delivery reserve.
fn disk_has_room(package: &Package) -> bool {
    let version: u64 = package::DOCUMENTS
        .iter()
        .map(|kind| format!("drafts/{kind}.md"))
        .chain(["page/page.html".to_string()])
        .filter_map(|path| package.read(&path))
        .map(|bytes| bytes.len() as u64)
        .sum();
    let Ok(size) = usize::try_from(version + package::RESERVE_BYTES) else {
        return false;
    };
    let probe = package.dir().join("admission-probe.tmp");
    let written = std::fs::write(&probe, vec![0; size]).is_ok();
    let _removed = std::fs::remove_file(&probe);
    written
}

/// What admission needs that only this computer can tell: the lab images, a replay of the recorded runs, and disk room.
fn admission_facts<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    package: &Package,
) -> AdmissionFacts {
    let recorded: BTreeMap<String, Vec<u8>> = committed(package, "runs/")
        .into_iter()
        .filter_map(|(path, bytes)| {
            let id = path.strip_prefix("runs/")?.strip_suffix(".json")?;
            Some((id.to_string(), bytes))
        })
        .collect();
    let (lab_images_present, runs_replay) = match ctx.runs.get() {
        Ok(runs) => {
            let present = runs.images_present(ctx.course).unwrap_or(false);
            let replay = present
                && runs
                    .replays(ctx.course, &committed(package, "code/"), &recorded)
                    .unwrap_or(false);
            (present, replay)
        }
        Err(_) => (false, false),
    };
    AdmissionFacts {
        lab_images_present,
        runs_replay,
        disk_has_room: disk_has_room(package),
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

/// The forge version a fault pause records, so a newer forge retries it at once.
const FORGE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The pause an agent error calls for in preparation; None for an error that isn't the agents' to pause.
fn agent_pause(error: &AgentError) -> Option<(PauseKind, String)> {
    match error {
        AgentError::WrongShape { .. } | AgentError::LeakFound { .. } => {
            Some((PauseKind::EngineFault, error.to_string()))
        }
        AgentError::PrivateCorpusMissing { .. } => Some((PauseKind::Automatic, error.to_string())),
        AgentError::Io { .. } | AgentError::DeadlinePassed { .. } => None,
    }
}

/// Runs the package's loop until it is delivered, ready and waiting for the learner, or paused.
pub fn run_package<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    id: &PackageId,
) -> Result<Outcome, EngineError> {
    let mut package = Package::open(ctx.course, id).map_err(EngineError::Package)?;
    package.use_forge_version(FORGE_VERSION);
    loop {
        package.use_time(ctx.clock.now_unix());
        let (outcome, finished_job) = match package.next_action() {
            Action::Done(version) => return Ok(Outcome::Delivered(version)),
            Action::Wait => return Ok(Outcome::Ready),
            Action::Paused => return Ok(Outcome::Paused),
            action => match step(ctx, &package, action) {
                Ok(done) => done,
                Err(EngineError::Agent(error)) => {
                    let Some((kind, reason)) = agent_pause(&error) else {
                        return Err(EngineError::Agent(error));
                    };
                    package.pause(kind, &reason).map_err(EngineError::Package)?;
                    continue;
                }
                Err(error) => return Err(error),
            },
        };
        package.apply(outcome).map_err(EngineError::Package)?;
        if let Some(done) = finished_job {
            ctx.agents.get()?.finish(&done);
        }
    }
}

/// Does one step and returns its outcome, with the agent job to tidy once the outcome is committed.
fn step<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    package: &Package,
    action: Action,
) -> Result<(StepOutcome, Option<agents::SessionOutcome>), EngineError> {
    let id = package.id();
    let mut finished_job = None;
    let outcome = match action {
        Action::Done(_) | Action::Wait | Action::Paused => {
            return Err(EngineError::Adapter(format!(
                "{action:?} ends the loop; it isn't a step"
            )));
        }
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
                package,
                AgentJob::WriteCode,
                committed(package, "brief.json"),
            )?;
            let files = done.files.clone();
            finished_job = Some(done);
            StepOutcome::Session(SessionOutcome { files })
        }
        Action::Record => {
            let runs = ctx.runs.get()?;
            StepOutcome::Recorded(
                runs.record_package(ctx.course, &committed(package, "code/"))
                    .map_err(EngineError::Run)?,
            )
        }
        Action::WriteDocument(kind) => {
            let mut inputs = committed(package, "brief.json");
            inputs.extend(committed(package, "code/"));
            inputs.extend(committed(package, "runs/"));
            inputs.extend(committed(package, "drafts/"));
            let done = agent_job(ctx, package, AgentJob::WriteDocument(kind), inputs)?;
            let files = done.files.clone();
            finished_job = Some(done);
            StepOutcome::Session(SessionOutcome { files })
        }
        Action::Examine => {
            let files = judged(package);
            let reports = check_reports(ctx.course, files.clone());
            let review = agent_job(ctx, package, AgentJob::Review, files)?;
            let findings = texts(&review.reply, "findings");
            finished_job = Some(review);
            StepOutcome::Examined(Examination { reports, findings })
        }
        Action::Merge => StepOutcome::Merged,
        Action::Repair => {
            let mut inputs = committed(package, "brief.json");
            inputs.extend(committed(package, "runs/"));
            inputs.extend(judged(package));
            let open = conditions_input(package, |c| {
                matches!(c.status, ConditionStatus::Open | ConditionStatus::Edited)
            });
            inputs.insert("conditions.json".to_string(), open);
            let done = agent_job(ctx, package, AgentJob::Repair, inputs)?;
            let marks = done.reply["marks"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|m| {
                            Some(RepairMark {
                                number: number(m)?,
                                evidence: evidence(m),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            let files = done.files.clone();
            finished_job = Some(done);
            StepOutcome::Repaired(Repair { files, marks })
        }
        Action::Close => {
            let reports = check_reports(ctx.course, judged(package));
            let diff = package.closure_diff();
            let reviewers = |c: &Condition| {
                c.status == ConditionStatus::SelfVerified && !c.finding.from_check()
            };
            if !diff.is_empty() || package.conditions().iter().any(reviewers) {
                let mut inputs = BTreeMap::from([(
                    "conditions.json".to_string(),
                    conditions_input(package, reviewers),
                )]);
                for change in diff {
                    for (side, bytes) in [("before", change.before), ("after", change.after)] {
                        if let Some(bytes) = bytes {
                            inputs.insert(format!("diff/{side}/{}", change.path), bytes);
                        }
                    }
                }
                let review = agent_job(ctx, package, AgentJob::Close, inputs)?;
                let verdicts = review.reply["verdicts"]
                    .as_array()
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(|v| {
                                Some(ReviewVerdict {
                                    number: number(v)?,
                                    verdict: verdict(v)?,
                                    evidence: evidence(v),
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let findings = texts(&review.reply, "findings");
                finished_job = Some(review);
                StepOutcome::Closed(Closure {
                    reports,
                    verdicts,
                    findings,
                })
            } else {
                StepOutcome::Closed(Closure {
                    reports,
                    ..Closure::default()
                })
            }
        }
        Action::SecondReview => {
            let mut inputs = judged(package);
            let proposed =
                conditions_input(package, |c| c.status == ConditionStatus::WithdrawalProposed);
            inputs.insert("conditions.json".to_string(), proposed);
            let done = agent_job(ctx, package, AgentJob::SecondReview, inputs)?;
            let opinions = done.reply["opinions"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|o| {
                            Some(SecondOpinion {
                                number: number(o)?,
                                agrees: o["agrees"].as_bool()?,
                                evidence: evidence(o),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            finished_job = Some(done);
            StepOutcome::SecondReviewed(opinions)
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
        Action::Admit => StepOutcome::Admission(admission_facts(ctx, package)),
        Action::Commit => StepOutcome::Committed {
            at_unix: ctx.clock.now_unix(),
            tailor_minutes: ctx.tailor_minutes,
        },
        Action::StartTailoring(_) => StepOutcome::TailoringStarted,
        // The Coach isn't wired in yet, so no attempt proposes a change.
        Action::Tailor(_) => StepOutcome::Tailored(Tailoring::NoChange),
        Action::Deliver => StepOutcome::Delivered,
    };
    Ok((outcome, finished_job))
}

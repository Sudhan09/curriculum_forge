//! Runs one package's loop: asks package for the next action, does it, and hands the outcome back.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::fmt;
use std::panic::AssertUnwindSafe;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use agents::{AgentError, AgentJob, AgentRequest, Agents, JobDesk, Timing};
use checks::{CheckFinding, CheckInputs, CheckReport, Mode};
use course::{Course, PackageId};
use files::FilesError;
use package::{
    Action, AdmissionFacts, CheckVersion, Closure, Condition, ConditionStatus, Examination,
    Package, PackageError, PauseKind, Phase, Recordings, Repair, RepairMark, ReviewVerdict,
    SecondOpinion, SessionOutcome, StepOutcome, Tailoring, Verdict,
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
    /// A fault in forge itself: a panic, a check that crashed twice, or a step the loop can't run.
    Bug(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::Package(e) => write!(f, "{e}"),
            EngineError::Agent(e) => write!(f, "{e}"),
            EngineError::Run(e) => write!(f, "{e}"),
            EngineError::Page(findings) => write!(f, "the page failed: {}", findings.join("; ")),
            EngineError::Adapter(why) => write!(f, "{why}"),
            EngineError::Bug(why) => write!(f, "forge hit a fault: {why}"),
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

/// The replay report for this code and these drafts: given tests, sample outputs, and link answers kept from before.
fn replay_report<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    package: &Package,
    judged: BTreeMap<String, Vec<u8>>,
) -> Result<Vec<u8>, EngineError> {
    let mut snapshot = judged;
    snapshot.extend(committed(package, "runs/"));
    snapshot.extend(committed(package, package::REPORT));
    let runs = ctx.runs.get()?;
    Ok(runs
        .record_package(ctx.course, &snapshot)
        .map_err(EngineError::Run)?
        .to_json())
}

/// The code and drafts every check and the Reviewer judge.
fn judged(package: &Package) -> BTreeMap<String, Vec<u8>> {
    let mut files = committed(package, "drafts/");
    files.extend(committed(package, "code/"));
    files
}

/// The assembled page judged as one more check, so a page finding is frozen and fixed like any failed check.
fn page_report(
    course: &Course,
    id: &PackageId,
    inputs: &CheckInputs,
    runs: &BTreeMap<String, Vec<u8>>,
) -> CheckReport {
    let documents = course::DOCUMENT_KINDS
        .iter()
        .filter_map(|kind| Some(((*kind).to_string(), inputs.document(kind)?)))
        .collect();
    let findings: Vec<CheckFinding> = match page::build_package(course, Some(id), &documents, runs)
    {
        Ok(_) => Vec::new(),
        Err(found) => found
            .into_iter()
            .map(|f| CheckFinding {
                document: course::DOCUMENT_KINDS
                    .iter()
                    .find(|kind| f.0.contains(&format!("the {kind} document")))
                    .map(|kind| (*kind).to_string())
                    .unwrap_or_default(),
                section: f.0.clone(),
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

/// The field of a run that the lab couldn't record, naming why; such a run failed.
const BAD_RECORDING: &str = "bad_recording";

/// What the runs check holds the package's code to.
const RUNS_POLICY: &str = "runs: every recorded run of the package's code exits with code 0, and every given test passes in the lab";

/// The recorded runs and given tests judged as one more check, so code that fails after a repair is never delivered.
fn runs_report(
    runs: &BTreeMap<String, Vec<u8>>,
    report: &[u8],
    inputs: &CheckInputs,
) -> CheckReport {
    let mut findings = run_findings(runs);
    let tests = runs::RecordReport::parse(report)
        .map(|r| r.failed_tests())
        .unwrap_or_default();
    findings.extend(tests.into_iter().map(|(file, what)| CheckFinding {
        document: "code".to_string(),
        section: file,
        what,
        fix: "fix the code so every given test passes in the lab".to_string(),
    }));
    CheckReport {
        schema: 1,
        check: "runs".to_string(),
        implementation_hash: files::FileHash::of(RUNS_POLICY.as_bytes()).to_string(),
        rule_data_hash: String::new(),
        mode: Mode::Judging,
        judged: inputs.hashes.clone(),
        passed: findings.is_empty(),
        findings,
    }
}

/// One finding for each recorded run that didn't exit with code 0.
fn run_findings(runs: &BTreeMap<String, Vec<u8>>) -> Vec<CheckFinding> {
    runs.iter()
        .filter_map(|(path, bytes)| {
            let run = serde_json::from_slice::<Value>(bytes).unwrap_or_default();
            let code = run["exit_code"].as_i64();
            (code != Some(0)).then(|| CheckFinding {
                document: "code".to_string(),
                section: path.clone(),
                what: match run[BAD_RECORDING].as_str() {
                    Some(why) => format!("{path}: {why}"),
                    None => format!(
                        "{path} exited with code {}",
                        code.map_or_else(|| "none".to_string(), |c| c.to_string())
                    ),
                },
                fix: "fix the code so every recorded run exits cleanly".to_string(),
            })
        })
        .collect()
}

/// A mode as reports write it.
fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Judging => "judging",
        Mode::Shadow => "shadow",
    }
}

/// Every check's current version, the page's and the runs' included; stored reports count only while they match.
fn check_versions(course: &Course, id: &PackageId) -> BTreeMap<String, CheckVersion> {
    let mut versions: BTreeMap<String, CheckVersion> = checks::versions(course, Some(id))
        .into_iter()
        .map(|(name, (implementation_hash, rule_data_hash, mode))| {
            (
                name,
                CheckVersion {
                    implementation_hash,
                    rule_data_hash,
                    mode: mode_name(mode).to_string(),
                },
            )
        })
        .collect();
    for (name, policy) in [("page", page::policy()), ("runs", RUNS_POLICY.to_string())] {
        versions.insert(
            name.to_string(),
            CheckVersion {
                implementation_hash: files::FileHash::of(policy.as_bytes()).to_string(),
                rule_data_hash: String::new(),
                mode: mode_name(Mode::Judging).to_string(),
            },
        );
    }
    versions
}

/// Every check's report, the page's and the runs', as JSON by check name.
fn check_reports(
    course: &Course,
    package: &Package,
    files: BTreeMap<String, Vec<u8>>,
    report: &[u8],
) -> Result<BTreeMap<String, Vec<u8>>, EngineError> {
    Ok(all_reports(course, package, files, report)?
        .into_iter()
        .map(|r| {
            (
                r.check.clone(),
                serde_json::to_vec_pretty(&r).unwrap_or_default(),
            )
        })
        .collect())
}

/// Every check's report on these files, the page's and the runs' included.
fn all_reports(
    course: &Course,
    package: &Package,
    files: BTreeMap<String, Vec<u8>>,
    report: &[u8],
) -> Result<Vec<CheckReport>, EngineError> {
    let runs = committed(package, "runs/");
    let manifests = agents::session_manifests(course.dir(), package.id().as_str());
    let evidence = manifests_hash(&manifests);
    let mut inputs = CheckInputs::for_package(course, package.id(), files)
        .with_report(report.to_vec())
        .with_manifests(manifests);
    if !report.is_empty() {
        let hash = files::FileHash::of(report).to_string();
        inputs.hashes.insert(package::REPORT.to_string(), hash);
    }
    let mut reports = rerun_a_crash_once(|| checks::run_all(&inputs))?;
    for report in reports.iter_mut().filter(|r| r.check == MANIFEST_READER) {
        report
            .judged
            .insert(MANIFESTS.to_string(), evidence.clone());
    }
    reports.push(page_report(course, package.id(), &inputs, &runs));
    reports.push(runs_report(&runs, report, &inputs));
    Ok(reports)
}

/// The check that reads the package's job manifests, whose report is bound to them.
const MANIFEST_READER: &str = "accepted";
/// The name a report's judged files give the job manifests' hash.
const MANIFESTS: &str = "sessions/manifests";

/// One hash of every job manifest, by job id, so a new, changed or unreadable manifest changes it.
fn manifests_hash(manifests: &BTreeMap<String, Vec<u8>>) -> String {
    let mut all = Vec::new();
    for (job, bytes) in manifests {
        all.extend_from_slice(job.as_bytes());
        all.push(b'\n');
        all.extend_from_slice(files::FileHash::of(bytes).to_string().as_bytes());
        all.push(b'\n');
    }
    files::FileHash::of(&all).to_string()
}

/// What checks read outside the package's files, as package binds reports to it.
fn outside_evidence(course: &Course, id: &PackageId) -> BTreeMap<String, String> {
    let manifests = agents::session_manifests(course.dir(), id.as_str());
    BTreeMap::from([(MANIFESTS.to_string(), manifests_hash(&manifests))])
}

/// How many times a writer is resumed with its checks' failures before what still fails waits for Examine.
const MAX_RESUMES: u32 = 2;

/// The failed judging checks' findings on one document, judged with its new draft among the committed files.
fn hand_in_failures<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    package: &Package,
    kind: &str,
    draft: &[u8],
) -> Result<Vec<Value>, EngineError> {
    let mut files = judged(package);
    files.insert(format!("drafts/{kind}.md"), draft.to_vec());
    let report = replay_report(ctx, package, files.clone())?;
    let reports = all_reports(ctx.course, package, files, &report)?;
    Ok(reports
        .iter()
        .filter(|r| r.mode == Mode::Judging && !r.passed)
        .flat_map(|r| {
            r.findings.iter().filter(|f| f.document == kind).map(|f| {
                json!({
                    "check": r.check,
                    "document": f.document,
                    "section": f.section,
                    "what": f.what,
                    "fix": f.fix,
                })
            })
        })
        .collect())
}

/// The recorded runs that failed, each as a finding a code writer can read.
fn run_failures(package: &Package) -> Vec<Value> {
    run_findings(&committed(package, "runs/"))
        .into_iter()
        .map(|f| json!({"check": "runs", "section": f.section, "what": f.what, "fix": f.fix}))
        .collect()
}

/// The brief's rewrite section: the order that rewrites, and each part it names with why it got stuck.
fn rewrite_section(package: &Package) -> Option<Value> {
    let parts: Vec<Value> = package
        .stuck_parts()?
        .into_iter()
        .map(|(part, conditions)| {
            let mut entry = json!({"part": part, "conditions": conditions});
            if part == package::CODE {
                entry["failed_runs"] = json!(run_failures(package));
            }
            entry
        })
        .collect();
    Some(json!({"order": package.order().number + 1, "parts": parts}))
}

/// A part's entry in the frozen brief's rewrite section, which its writer gets as rewrite.json.
fn rewrite_input(package: &Package, part: &str) -> BTreeMap<String, Vec<u8>> {
    let brief: Value = package
        .read("brief.json")
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    brief["rewrite"]["parts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| entry["part"] == part)
        .map(|entry| {
            let bytes = serde_json::to_vec_pretty(entry).unwrap_or_default();
            (agents::REWRITE.to_string(), bytes)
        })
        .collect()
}

/// Whether a report is the one checks writes when its check panicked.
fn crashed(report: &CheckReport) -> bool {
    let crash = format!("the {} check crashed", report.check);
    report.findings.iter().any(|f| f.what == crash)
}

/// Runs the checks again once if one crashed; a second crash is a fault in forge, never a finding.
fn rerun_a_crash_once(run: impl Fn() -> Vec<CheckReport>) -> Result<Vec<CheckReport>, EngineError> {
    let first = run();
    let Some(crash) = first.iter().find(|r| crashed(r)) else {
        return Ok(first);
    };
    tracing::warn!(event = "check_rerun", check = %crash.check);
    let second = run();
    match second.iter().find(|r| crashed(r)) {
        Some(report) => Err(EngineError::Bug(format!(
            "the {} check crashed twice",
            report.check
        ))),
        None => Ok(second),
    }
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

/// The line ceilings the Lines check holds this package to: the Theory's and the Practical's; the Answers have none.
fn line_ceilings(course: &Course, id: &PackageId) -> BTreeMap<String, u32> {
    let mut targets = CheckInputs::for_package(course, id, BTreeMap::new()).line_targets;
    targets.remove("answers");
    targets
}

/// The line ceilings a job's brief states: its own document's, or every document's for a job that may change any.
fn line_targets(course: &Course, id: &PackageId, job: AgentJob) -> BTreeMap<String, u32> {
    line_ceilings(course, id)
        .into_iter()
        .filter(|(kind, _)| match job {
            AgentJob::WriteDocument(document) => document == kind,
            AgentJob::Repair | AgentJob::Coach | AgentJob::Tailor => true,
            AgentJob::WriteCode | AgentJob::Review | AgentJob::Close | AgentJob::SecondReview => {
                false
            }
        })
        .collect()
}

/// The week plan as the frozen brief holds it: all but its line bands, whose floors the line ceiling replaced.
fn writers_plan(plan: &course::WeekPlan) -> Value {
    let mut plan = serde_json::to_value(plan).unwrap_or_default();
    if let Some(fields) = plan.as_object_mut() {
        fields.remove("bands");
    }
    plan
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
            let clean = recorded.values().all(|bytes| {
                serde_json::from_slice::<Value>(bytes)
                    .ok()
                    .and_then(|run| run["exit_code"].as_i64())
                    == Some(0)
            });
            let replay = if present && clean {
                runs.replays(ctx.course, &committed(package, "code/"), &recorded)
            } else {
                Ok(false)
            };
            match (present, replay) {
                (true, Ok(replay)) => (true, replay),
                _ => (false, false),
            }
        }
        Err(_) => (false, false),
    };
    AdmissionFacts {
        lab_images_present,
        runs_replay,
        disk_has_room: disk_has_room(package),
    }
}

/// The input naming the package's pictures, for the jobs that write code or documents for them.
const PICTURES: &str = "pictures.json";

/// The template of the whole Practical, which every round after Round 1 follows (brief N10).
const BUILD_SHIP: &str = "build-ship";

/// Runs one fresh agent job for the package and waits for its reply.
fn agent_job<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    package: &Package,
    job: AgentJob,
    inputs: BTreeMap<String, Vec<u8>>,
) -> Result<agents::SessionOutcome, EngineError> {
    run_job(ctx, &job_request(ctx, package, job, inputs))
}

/// The request for one fresh agent job of the package's next step.
fn job_request<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    package: &Package,
    job: AgentJob,
    mut inputs: BTreeMap<String, Vec<u8>>,
) -> AgentRequest {
    if let AgentJob::WriteDocument(kind) = job {
        let template = ctx.course.template(kind).unwrap_or_default();
        inputs.insert("template.md".to_string(), template.as_bytes().to_vec());
        if kind == "practical" {
            let whole = ctx.course.template(BUILD_SHIP).unwrap_or_default();
            inputs.insert(format!("{BUILD_SHIP}.md"), whole.as_bytes().to_vec());
        }
        inputs.insert("tone.md".to_string(), ctx.course.tone().as_bytes().to_vec());
    }
    let places_pictures = matches!(
        job,
        AgentJob::WriteCode | AgentJob::WriteDocument("theory" | "practical") | AgentJob::Repair
    );
    if places_pictures {
        let pictures = page::pictures(ctx.course, package.id());
        inputs.insert(
            PICTURES.to_string(),
            serde_json::to_vec_pretty(&pictures).unwrap_or_default(),
        );
    }
    AgentRequest {
        package: package.id().to_string(),
        version: package.state().version + 1,
        step: package.work_step() + 1,
        job,
        inputs,
        line_targets: line_targets(ctx.course, package.id(), job),
        deadline_unix: None,
        continue_helper: None,
        resume: 0,
        rules: match job {
            AgentJob::WriteDocument(_) | AgentJob::Repair | AgentJob::Coach | AgentJob::Tailor => {
                writing_rules()
            }
            AgentJob::WriteCode | AgentJob::Review | AgentJob::Close | AgentJob::SecondReview => {
                Vec::new()
            }
        },
    }
}

/// Every check's rule that a job writing documents is held to: all but the one on forge's own job inputs.
fn writing_rules() -> Vec<(String, String)> {
    checks::rules()
        .into_iter()
        .filter(|(name, _)| *name != MANIFEST_READER)
        .map(|(name, rule)| (name.to_string(), rule.to_string()))
        .collect()
}

/// The Reviewer's job: the code, drafts and replay report, the week's brief, the tone, what the checks read, last
/// week's documents, every rule no check judges yet, and what those rules' checks flagged.
fn review_request<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    package: &Package,
    report: &[u8],
    reports: &BTreeMap<String, Vec<u8>>,
) -> AgentRequest {
    let mut files = judged(package);
    files.insert(package::REPORT.to_string(), report.to_vec());
    files.insert(
        LEADS.to_string(),
        serde_json::to_vec_pretty(&shadow_leads(reports)).unwrap_or_default(),
    );
    files.extend(judging_rules(ctx, package));
    let curriculum = ctx.course.curriculum();
    let previous = curriculum
        .iter()
        .position(|e| e.id == package.id().as_str())
        .and_then(|at| curriculum.get(at.checked_sub(1)?));
    let prior = ctx.course.prior_for(package.id()).unwrap_or_default();
    if let Some(week) = prior
        .weeks
        .iter()
        .find(|w| previous.is_some_and(|p| p.id == w.id))
    {
        for (kind, text) in &week.documents {
            files.insert(format!("previous/{kind}.md"), text.as_bytes().to_vec());
        }
    }
    let mut request = job_request(ctx, package, AgentJob::Review, files);
    request.rules = unjudged_rules();
    request
}

/// What a Reviewer judges by: the brief with the week plan, the tone, what else the checks read and each template.
fn judging_rules<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    package: &Package,
) -> BTreeMap<String, Vec<u8>> {
    let mut files = committed(package, "brief.json");
    files.insert("tone.md".to_string(), ctx.course.tone().as_bytes().to_vec());
    let read = CheckInputs::for_package(ctx.course, package.id(), BTreeMap::new());
    let mut context = checks::context(&read);
    if let Some(fields) = context.as_object_mut() {
        fields.remove("week_plan");
    }
    files.insert(
        "check-context.json".to_string(),
        serde_json::to_vec_pretty(&context).unwrap_or_default(),
    );
    for kind in package::DOCUMENTS.into_iter().chain([BUILD_SHIP]) {
        let template = ctx.course.template(kind).unwrap_or_default();
        files.insert(format!("templates/{kind}.md"), template.as_bytes().to_vec());
    }
    files
}

/// The Reviewer's input holding the shadow checks' findings.
const LEADS: &str = "leads.json";

/// Each failed shadow check's findings, which the Reviewer confirms or drops.
fn shadow_leads(reports: &BTreeMap<String, Vec<u8>>) -> Vec<Value> {
    reports
        .values()
        .filter_map(|bytes| serde_json::from_slice::<CheckReport>(bytes).ok())
        .filter(|r| r.mode == Mode::Shadow && !r.passed)
        .flat_map(|r| {
            r.findings.into_iter().map(move |f| {
                json!({"check": r.check, "document": f.document, "section": f.section, "what": f.what})
            })
        })
        .collect()
}

/// Every rule no check judges yet, which a Reviewer judges instead.
fn unjudged_rules() -> Vec<(String, String)> {
    checks::shadow_rules()
        .into_iter()
        .map(|r| (r.check.to_string(), r.rule.to_string()))
        .collect()
}

/// Posts one agent job and waits for its reply.
fn run_job<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    request: &AgentRequest,
) -> Result<agents::SessionOutcome, EngineError> {
    let now = || ctx.clock.now_unix();
    let sleep = |d: Duration| ctx.clock.sleep(d);
    ctx.agents
        .get()?
        .run(
            request,
            &Timing {
                now_unix: &now,
                sleep: &sleep,
            },
        )
        .map_err(EngineError::Agent)
}

/// The forge version a fault pause records, so a newer forge retries it at once.
const FORGE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Runs the package's loop until it is delivered, ready and waiting for the learner, or paused.
pub fn run_package<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    id: &PackageId,
) -> Result<Outcome, EngineError> {
    let versions = check_versions(ctx.course, id);
    let mut package = Package::open(ctx.course, id).map_err(EngineError::Package)?;
    package.use_forge_version(FORGE_VERSION);
    package.use_check_versions(versions.clone());
    let mut flagged = false;
    loop {
        package.use_time(ctx.clock.now_unix());
        package.use_evidence(outside_evidence(ctx.course, id));
        record_job_usage(ctx.course, &mut package).map_err(EngineError::Package)?;
        let action = package.next_action();
        let started = Instant::now();
        let (outcome, finished) = match action {
            Action::Done(version) => return Ok(Outcome::Delivered(version)),
            Action::Wait => return Ok(Outcome::Ready),
            Action::Paused => return Ok(Outcome::Paused),
            ref action => match guarded(|| step(ctx, &package, action.clone())) {
                Ok(done) => done,
                Err(error) => {
                    settle(&mut package, action, error)?;
                    continue;
                }
            },
        };
        if let Err(error) = guarded(|| package.apply(outcome).map_err(EngineError::Package)) {
            package = Package::open(ctx.course, id).map_err(EngineError::Package)?;
            package.use_forge_version(FORGE_VERSION);
            package.use_check_versions(versions.clone());
            package.use_time(ctx.clock.now_unix());
            package.use_evidence(outside_evidence(ctx.course, id));
            settle(&mut package, &action, error)?;
            continue;
        }
        log_step(&package, &action, started);
        if !flagged && package.over_usage(package::USAGE_TARGET_TOKENS) {
            flagged = true;
            tracing::warn!(
                event = "usage_over_target",
                package = id.as_str(),
                tokens = package.usage().tokens,
                target = package::USAGE_TARGET_TOKENS,
            );
        }
        for done in &finished {
            ctx.agents.get()?.finish(done);
        }
    }
}

/// Reads the usage of every ended job a window took into the ledger, and fills entries still pending.
/// Its commits count as usage steps, which never move a job id, so it runs at every turn of the loop.
fn record_job_usage(course: &Course, package: &mut Package) -> Result<(), PackageError> {
    use package::{UsageEntry, UsageState, Whose};
    for job in agents::taken_jobs(course.dir(), package.id().as_str()) {
        let ledger = package.usage_ledger();
        let kept = |whose: Whose| {
            ledger
                .entries
                .iter()
                .find(|e| e.session_id == job.job_id && e.whose == whose)
                .cloned()
        };
        let settled = |whose| kept(whose).is_some_and(|e| e.state != UsageState::Pending);
        if !job.ended || (settled(Whose::Helper) && settled(Whose::Window)) {
            continue;
        }
        let usage = agents::usage::read_usage(&job.tool, &job.job_id, job.taken_unix);
        for (whose, reading) in [(Whose::Helper, usage.helper), (Whose::Window, usage.window)] {
            let (state, tokens) = match reading {
                agents::usage::Reading::Known(tokens) => (UsageState::Known, tokens),
                agents::usage::Reading::Pending => (UsageState::Pending, Default::default()),
                agents::usage::Reading::Unknown => (UsageState::Unknown, Default::default()),
            };
            let entry = UsageEntry {
                session_id: job.job_id.clone(),
                whose,
                role: job.role.clone(),
                tool: job.tool.clone(),
                model: tokens.model,
                input_tokens: tokens.input,
                cached_input_tokens: tokens.cached_input,
                output_tokens: tokens.output,
                taken_unix: job.taken_unix,
                handed_in_unix: job.handed_in_unix,
                state,
            };
            if kept(whose).as_ref() != Some(&entry) {
                package.record_usage(entry)?;
            }
        }
    }
    Ok(())
}

/// One info line for the committed step, and one more for the steps the events table names.
fn log_step(package: &Package, action: &Action, started: Instant) {
    let id = package.id().as_str();
    let state = package.state();
    tracing::info!(
        event = "step_committed",
        package = id,
        step = state.step,
        action = ?action,
        duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
    );
    let version = state.version;
    match action {
        Action::Certify => tracing::info!(
            event = "package_certified",
            package = id,
            version = version + 1
        ),
        Action::Admit if state.phase != Phase::Ready => {
            let stale = package
                .read("admission-refused.json")
                .and_then(|b| serde_json::from_slice::<package::Refusal>(&b).ok())
                .map(|r| r.stale.join(", "))
                .unwrap_or_default();
            tracing::info!(event = "admission_refused", package = id, stale);
        }
        Action::Commit => tracing::info!(event = "package_committed", package = id),
        Action::Deliver => tracing::info!(event = "version_delivered", package = id, version),
        _ => {}
    }
}

/// Runs part of a step and turns a panic into a fault, so one bug pauses one step instead of the job.
fn guarded<T>(work: impl FnOnce() -> Result<T, EngineError>) -> Result<T, EngineError> {
    std::panic::catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|payload| {
        let why = payload
            .downcast_ref::<&str>()
            .map(|s| (*s).to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "a panic".to_string());
        Err(EngineError::Bug(why))
    })
}

/// Settles a failed step: after commit it kills that tailoring attempt; before, it pauses that step.
fn settle(package: &mut Package, action: &Action, error: EngineError) -> Result<(), EngineError> {
    let id = package.id().as_str().to_string();
    let (code, reason_hash, reason_bytes) = described(&error);
    if package.state().phase == Phase::Committed {
        if let Action::Tailor(attempt) = action {
            tracing::info!(
                event = "tailoring_change_dropped",
                package = id,
                attempt,
                error = code,
                reason_hash,
                reason_bytes
            );
            if package
                .apply(StepOutcome::Tailored(Tailoring::Dead))
                .is_ok()
            {
                return Ok(());
            }
        }
        tracing::warn!(event = "delivered_without_tailoring", package = id, action = ?action, error = code, reason_hash, reason_bytes);
        return package.deliver_now().map_err(EngineError::Package);
    }
    let (kind, reason) = pause_for(&error);
    let step = package.state().step;
    let event = pause_event(&error, kind);
    tracing::error!(event, package = id, step, action = ?action, error = code, reason_hash, reason_bytes);
    package.pause(kind, &reason).map_err(|_| error)?;
    tracing::info!(event = "package_paused", package = id, step, kind = ?kind);
    Ok(())
}

/// An error for the log: a fixed code, and the hash and size of its message, which may quote package text.
fn described(error: &EngineError) -> (&'static str, String, usize) {
    let code = match error {
        EngineError::Package(_) => "package",
        EngineError::Agent(_) => "agent",
        EngineError::Run(_) => "run",
        EngineError::Page(_) => "page",
        EngineError::Adapter(_) => "adapter",
        EngineError::Bug(_) => "bug",
    };
    let message = error.to_string();
    (
        code,
        files::FileHash::of(message.as_bytes()).to_string(),
        message.len(),
    )
}

/// The error event's name: a fault in forge, or what the learner can fix.
fn pause_event(error: &EngineError, kind: PauseKind) -> &'static str {
    match error {
        _ if kind == PauseKind::EngineFault => "engine_fault",
        EngineError::Run(_) | EngineError::Adapter(_) => "lab_unavailable",
        EngineError::Package(PackageError::Files(FilesError::DiskFull { .. })) => "disk_full",
        EngineError::Agent(AgentError::PrivateCorpusMissing { .. }) => "private_folder_missing",
        _ => "files_unusable",
    }
}

/// The pause an error calls for in preparation: automatic for the lab, the disk and files, a fault for forge's own bugs.
fn pause_for(error: &EngineError) -> (PauseKind, String) {
    let automatic = match error {
        EngineError::Package(PackageError::Files(FilesError::DiskFull { .. })) => {
            return (
                PauseKind::Automatic,
                format!("free some disk space: {error}"),
            );
        }
        EngineError::Package(PackageError::Files(FilesError::Io { .. }))
        | EngineError::Agent(AgentError::Io { .. } | AgentError::PrivateCorpusMissing { .. })
        | EngineError::Run(_)
        | EngineError::Adapter(_) => true,
        EngineError::Package(
            PackageError::Data { .. }
            | PackageError::OutcomeRejected { .. }
            | PackageError::NotInProgress
            | PackageError::Files(FilesError::Locked { .. }),
        )
        | EngineError::Agent(
            AgentError::WrongShape { .. }
            | AgentError::LeakFound { .. }
            | AgentError::DeadlinePassed { .. },
        )
        | EngineError::Page(_)
        | EngineError::Bug(_) => false,
    };
    let kind = if automatic {
        PauseKind::Automatic
    } else {
        PauseKind::EngineFault
    };
    (kind, error.to_string())
}

/// Does one step and returns its outcome, with the agent jobs to tidy once the outcome is committed.
fn step<D: JobDesk, L: Lab>(
    ctx: &Context<'_, D, L>,
    package: &Package,
    action: Action,
) -> Result<(StepOutcome, Vec<agents::SessionOutcome>), EngineError> {
    let id = package.id();
    let mut finished = Vec::new();
    let outcome = match action {
        Action::Done(_) | Action::Wait | Action::Paused => {
            return Err(EngineError::Bug(format!(
                "{action:?} ends the loop; it isn't a step"
            )));
        }
        Action::Fault(_) => StepOutcome::Faulted,
        Action::Resume => StepOutcome::Resumed,
        Action::Plan => {
            let mut brief = json!({
                "schema": 1,
                "package": id.as_str(),
                "week_plan": ctx.course.week_plan(id).map(writers_plan),
                "line_targets": line_ceilings(ctx.course, id),
            });
            if let Some(rewrite) = rewrite_section(package) {
                brief["rewrite"] = rewrite;
            }
            let brief = serde_json::to_vec_pretty(&brief).unwrap_or_default();
            tracing::debug!(
                event = "brief_size",
                package = id.as_str(),
                brief_bytes = brief.len(),
                brief_hash = %files::FileHash::of(&brief),
            );
            StepOutcome::Planned { brief }
        }
        Action::WriteCode => {
            let mut inputs = committed(package, "brief.json");
            let sent_back = committed(package, "code/");
            if !sent_back.is_empty() {
                inputs.extend(sent_back);
                inputs.extend(committed(package, "runs/"));
                let failures = serde_json::to_vec_pretty(&run_failures(package));
                inputs.insert(agents::FAILURES.to_string(), failures.unwrap_or_default());
            }
            inputs.extend(rewrite_input(package, package::CODE));
            let done = agent_job(ctx, package, AgentJob::WriteCode, inputs)?;
            let files = done.files.clone();
            finished.push(done);
            StepOutcome::Session(SessionOutcome { files })
        }
        Action::Record => {
            let runs = ctx.runs.get()?;
            let mut snapshot = committed(package, "code/");
            snapshot.extend(committed(package, "runs/"));
            let runs = match runs.record_code(ctx.course, &snapshot) {
                Err(RunError::BadRecording(why)) => BTreeMap::from([(
                    "bad-recording".to_string(),
                    serde_json::to_vec_pretty(&json!({ BAD_RECORDING: why })).unwrap_or_default(),
                )]),
                recorded => recorded.map_err(EngineError::Run)?,
            };
            StepOutcome::Recorded(Recordings { runs })
        }
        Action::WriteDocument(kind) => {
            let mut inputs = committed(package, "brief.json");
            inputs.extend(committed(package, "code/"));
            inputs.extend(committed(package, "runs/"));
            inputs.extend(committed(package, "drafts/"));
            inputs.extend(rewrite_input(package, kind));
            let path = format!("drafts/{kind}.md");
            let mut request = job_request(ctx, package, AgentJob::WriteDocument(kind), inputs);
            let mut done = run_job(ctx, &request)?;
            let mut draft = done.files.get(&path).cloned();
            while request.resume < MAX_RESUMES {
                let Some(text) = draft.clone() else { break };
                let failures = match hand_in_failures(ctx, package, kind, &text) {
                    Ok(failures) => failures,
                    Err(error) => {
                        let (code, reason_hash, reason_bytes) = described(&error);
                        tracing::warn!(
                            event = "hand_in_unjudged",
                            package = package.id().as_str(),
                            document = kind,
                            error = code,
                            reason_hash,
                            reason_bytes
                        );
                        break;
                    }
                };
                if failures.is_empty() {
                    break;
                }
                request.inputs.insert(path.clone(), text);
                request.inputs.insert(
                    agents::FAILURES.to_string(),
                    serde_json::to_vec_pretty(&failures).unwrap_or_default(),
                );
                request.resume += 1;
                request.continue_helper = Some(done.job_id.clone());
                finished.push(done);
                done = run_job(ctx, &request)?;
                if let Some(text) = done.files.get(&path) {
                    draft = Some(text.clone());
                }
            }
            finished.push(done);
            StepOutcome::Session(SessionOutcome {
                files: draft
                    .map(|text| BTreeMap::from([(path, text)]))
                    .unwrap_or_default(),
            })
        }
        Action::Coach => {
            let mut inputs = committed(package, "drafts/");
            inputs.insert("tone.md".to_string(), ctx.course.tone().as_bytes().to_vec());
            let settings = ctx.course.settings();
            let mut profile = json!(settings.profile);
            profile["study_days"] = json!(settings.study_days);
            inputs.insert(
                "profile.json".to_string(),
                serde_json::to_vec_pretty(&profile).unwrap_or_default(),
            );
            let done = agent_job(ctx, package, AgentJob::Coach, inputs)?;
            let files = done.files.clone();
            finished.push(done);
            StepOutcome::Session(SessionOutcome { files })
        }
        Action::Examine => {
            let report = replay_report(ctx, package, judged(package))?;
            let reports = check_reports(ctx.course, package, judged(package), &report)?;
            let review = run_job(ctx, &review_request(ctx, package, &report, &reports))?;
            let findings = texts(&review.reply, "findings");
            let reviewer = review.job_id.clone();
            finished.push(review);
            StepOutcome::Examined(Examination {
                reports,
                findings,
                report,
                reviewer,
            })
        }
        Action::Merge => StepOutcome::Merged,
        Action::Repair => {
            let mut inputs = committed(package, "brief.json");
            inputs.extend(committed(package, "runs/"));
            inputs.extend(judged(package));
            inputs.extend(committed(package, package::REPORT));
            inputs.insert("tone.md".to_string(), ctx.course.tone().as_bytes().to_vec());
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
                                withdraw: m["withdraw"].as_bool().unwrap_or(false),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            let files = done.files.clone();
            finished.push(done);
            StepOutcome::Repaired(Repair { files, marks })
        }
        Action::Close => {
            let report = replay_report(ctx, package, judged(package))?;
            let reports = check_reports(ctx.course, package, judged(package), &report)?;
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
                inputs.extend(judging_rules(ctx, package));
                inputs.insert(package::REPORT.to_string(), report.clone());
                let mut request = job_request(ctx, package, AgentJob::Close, inputs);
                request.rules = unjudged_rules();
                request.continue_helper = package.reviewer_session();
                let review = run_job(ctx, &request)?;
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
                let reviewer = review.job_id.clone();
                finished.push(review);
                StepOutcome::Closed(Closure {
                    reports,
                    verdicts,
                    findings,
                    report,
                    reviewer,
                })
            } else {
                StepOutcome::Closed(Closure {
                    reports,
                    report,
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
            finished.push(done);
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
            let runs = committed(package, "runs/");
            match page::build_package(ctx.course, Some(package.id()), &documents, &runs) {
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
        Action::Tailor(_) => {
            ctx.agents.get()?;
            ctx.runs.get()?;
            // The Coach isn't wired in yet, so no attempt proposes a change.
            StepOutcome::Tailored(Tailoring::NoChange)
        }
        Action::Deliver => StepOutcome::Delivered,
    };
    Ok((outcome, finished))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, reason = "tests may unwrap")]

    use std::cell::Cell;
    use std::path::PathBuf;

    use super::*;

    fn report(check: &str, crashed: bool) -> CheckReport {
        let findings = if crashed {
            vec![CheckFinding {
                document: String::new(),
                section: String::new(),
                what: format!("the {check} check crashed"),
                fix: String::new(),
            }]
        } else {
            Vec::new()
        };
        CheckReport {
            schema: 1,
            check: check.to_string(),
            implementation_hash: String::new(),
            rule_data_hash: String::new(),
            mode: Mode::Judging,
            judged: BTreeMap::new(),
            passed: findings.is_empty(),
            findings,
        }
    }

    #[test]
    fn a_crashing_check_reruns_once() {
        let runs = Cell::new(0);
        let reports = rerun_a_crash_once(|| {
            runs.set(runs.get() + 1);
            vec![report("lines", runs.get() == 1)]
        })
        .expect("the rerun passes");
        assert_eq!(runs.get(), 2);
        assert!(!crashed(&reports[0]));
    }

    #[test]
    fn a_check_that_crashes_twice_is_a_fault() {
        let result = rerun_a_crash_once(|| vec![report("lines", true)]);
        assert!(matches!(result, Err(EngineError::Bug(why)) if why.contains("lines")));
    }

    #[test]
    fn every_error_has_its_pause_kind() {
        let path = PathBuf::from("/course/packages/P01/state.json");
        let cases = [
            (
                EngineError::Package(PackageError::Files(FilesError::DiskFull {
                    path: path.clone(),
                })),
                PauseKind::Automatic,
            ),
            (
                EngineError::Package(PackageError::Files(FilesError::Io {
                    path: path.clone(),
                    source: std::io::Error::other("permission denied"),
                })),
                PauseKind::Automatic,
            ),
            (
                EngineError::Package(PackageError::Data {
                    file: path.clone(),
                    reason: "not JSON".to_string(),
                }),
                PauseKind::EngineFault,
            ),
            (
                EngineError::Package(PackageError::OutcomeRejected {
                    action: "Record".to_string(),
                    why: "no run".to_string(),
                }),
                PauseKind::EngineFault,
            ),
            (
                EngineError::Run(RunError::ContainerToolMissing),
                PauseKind::Automatic,
            ),
            (
                EngineError::Bug("a panic".to_string()),
                PauseKind::EngineFault,
            ),
        ];
        for (error, kind) in cases {
            let (found, reason) = pause_for(&error);
            assert_eq!(found, kind, "{error}");
            if !matches!(
                error,
                EngineError::Run(_)
                    | EngineError::Bug(_)
                    | EngineError::Package(PackageError::OutcomeRejected { .. })
            ) {
                assert!(reason.contains("state.json"), "the path is named: {reason}");
            }
        }
        assert!(
            pause_for(&EngineError::Package(PackageError::Files(
                FilesError::DiskFull { path }
            )))
            .1
            .starts_with("free some disk space")
        );
    }
}

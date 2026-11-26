//! The next action, decided from the package's committed evidence, and how each step's outcome is applied.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::admission::{self, Admission, Current};
use crate::conditions::ConditionStatus;
use crate::orders::{CODE, MAX_ORDERS, Order, cap, dropped};
use crate::pause::PauseKind;
use crate::repair::{Closure, Repair, SecondOpinion};
use crate::stale::CheckVersion;
use crate::store::{self, CommitStage};
use crate::tailor::{self, Attempt, MAX_TAILORING, Tailoring};
use crate::{Package, PackageError, Phase, SCHEMA, VerifiedPage};

/// Spare space pre-written at commit and released only after delivery's state is durable.
pub const RESERVE_BYTES: u64 = 64 * 1024;

/// The three documents of a package, written in this order.
pub const DOCUMENTS: [&str; 3] = ["theory", "practical", "answers"];

/// Where each check step keeps the replay report its checks judged.
pub const REPORT: &str = "replay/report.json";

/// What the engine should do next for a package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Plan,
    WriteCode,
    Record,
    WriteDocument(&'static str),
    Coach,
    Examine,
    Merge,
    Repair,
    Close,
    SecondReview,
    Accept,
    Certify,
    Admit,
    Commit,
    StartTailoring(u32),
    Tailor(u32),
    Deliver,
    Fault(&'static str),
    Resume,
    Paused,
    Wait,
    Done(u32),
}

/// The files an agent job handed in, by their path inside the package.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionOutcome {
    pub files: BTreeMap<String, Vec<u8>>,
}

/// The runs recorded for the package's code, as recorded-run JSON by recording id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recordings {
    pub runs: BTreeMap<String, Vec<u8>>,
}

/// Every check report by check name, and each Reviewer finding as its JSON text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Examination {
    pub reports: BTreeMap<String, Vec<u8>>,
    pub findings: Vec<String>,
    /// replay/report.json as the checks saw it; empty keeps the stored one.
    pub report: Vec<u8>,
    /// The Reviewer's job id, which a closure continues; empty when no Reviewer ran.
    pub reviewer: String,
}

/// The facts admission needs that only the engine can gather, in seconds and with no model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdmissionFacts {
    pub lab_images_present: bool,
    pub runs_replay: bool,
    pub disk_has_room: bool,
}

/// The result of one step, handed back to the package to commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepOutcome {
    Planned { brief: Vec<u8> },
    Session(SessionOutcome),
    Recorded(Recordings),
    Examined(Examination),
    Merged,
    Repaired(Repair),
    Closed(Closure),
    SecondReviewed(Vec<SecondOpinion>),
    Accepted,
    Certified { page: VerifiedPage },
    Admission(AdmissionFacts),
    Committed { at_unix: u64, tailor_minutes: u64 },
    TailoringStarted,
    Tailored(Tailoring),
    Delivered,
    Faulted,
    Resumed,
}

/// examination.json, acceptance.json and admission.json: every committed file's hash when the step ran.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileHashes {
    pub schema: u32,
    pub files: BTreeMap<String, String>,
}

/// review/session.json: the job of the Reviewer that last judged the package, which the next closure continues.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewerSession {
    pub schema: u32,
    pub job_id: String,
}

impl ReviewerSession {
    fn new(job_id: String) -> ReviewerSession {
        ReviewerSession {
            schema: SCHEMA,
            job_id,
        }
    }
}

/// Where the Reviewer's latest job id is kept.
pub(crate) const REVIEWER: &str = "review/session.json";

/// review/findings.json: the Reviewer's findings, each as its JSON text.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewFindings {
    pub schema: u32,
    pub findings: Vec<String>,
}

/// certificate.json: every committed file's hash at the moment the package was certified.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Certificate {
    pub schema: u32,
    pub package: String,
    pub files: BTreeMap<String, String>,
    pub checks: BTreeMap<String, CheckVersion>,
    pub previous: Option<String>,
    /// Outside evidence the stored reports were bound to, such as the job manifests.
    #[serde(default)]
    pub evidence: BTreeMap<String, String>,
}

/// coach.json: the version whose drafts the Coach tailored, so it runs once per version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coaching {
    pub schema: u32,
    pub version: u32,
}

/// Where package keeps the Coach's record.
pub const COACHED: &str = "coach.json";

/// admission-refused.json: the stale things the last refusal named, which preparation redoes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refusal {
    pub schema: u32,
    pub stale: Vec<String>,
    /// How many admissions in a row found the recorded runs don't replay.
    #[serde(default)]
    pub replay_refusals: u32,
}

/// Admissions in a row whose runs don't replay before preparation stops as a fault.
pub const MAX_REPLAY_REFUSALS: u32 = 3;

/// commit.json: written once, with the deadline that no pause or restart moves.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommitRecord {
    pub schema: u32,
    pub at_unix: u64,
    pub deadline_unix: u64,
}

fn json<T: Serialize>(value: &T) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(value).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

fn hashes(files: BTreeMap<String, String>) -> FileHashes {
    FileHashes {
        schema: SCHEMA,
        files,
    }
}

fn has_prefix(index: &BTreeMap<String, String>, prefix: &str) -> bool {
    index.keys().any(|k| k.starts_with(prefix))
}

fn draft(kind: &str) -> String {
    format!("drafts/{kind}.md")
}

impl Package {
    /// The job id of the Reviewer that last judged the package, for the next closure to continue.
    pub fn reviewer_session(&self) -> Option<String> {
        self.read(REVIEWER)
            .and_then(|b| serde_json::from_slice::<ReviewerSession>(&b).ok())
            .map(|s| s.job_id)
    }

    /// The next action, a pure function of the committed evidence: the first matching rule wins.
    pub fn next_action(&self) -> Action {
        let state = &self.state;
        let has = |path: &str| state.index.contains_key(path);
        match state.phase {
            Phase::Delivered => return Action::Done(state.version),
            Phase::Committed => return self.after_commit(),
            Phase::Ready if !self.certificate_holds() => return Action::Admit,
            Phase::Ready if state.requested && has("admission.json") => return Action::Commit,
            Phase::Ready if state.requested => return Action::Admit,
            Phase::Ready => return Action::Wait,
            Phase::Paused if self.may_resume() => return Action::Resume,
            Phase::Paused => return Action::Paused,
            Phase::Preparing => {}
        }
        let decides = |path: &str| !path.contains('/') && path.ends_with(".json");
        if state
            .index
            .keys()
            .any(|path| decides(path) && self.read(path).is_none())
        {
            return Action::Fault("a committed record changed after the package opened");
        }
        if self.order_end().is_some() {
            if self.order().number >= MAX_ORDERS {
                return Action::Fault("a third order ended open");
            }
            return Action::Plan;
        }
        if self.replay_refusals() >= MAX_REPLAY_REFUSALS {
            return Action::Fault("the recorded runs never replay the same way");
        }
        if !has("brief.json") {
            return Action::Plan;
        }
        if !has_prefix(&state.index, "code/") {
            return Action::WriteCode;
        }
        if !has_prefix(&state.index, "runs/") || self.stale().recordings {
            return Action::Record;
        }
        if self.runs_failed() && (!self.has_document() || self.bad_recording()) {
            return Action::WriteCode;
        }
        if let Some(kind) = DOCUMENTS.into_iter().find(|kind| !has(&draft(kind))) {
            return Action::WriteDocument(kind);
        }
        if self.coached() != Some(state.version + 1) {
            return Action::Coach;
        }
        if !has("examination.json") {
            return Action::Examine;
        }
        if !has("conditions.json") {
            return Action::Merge;
        }
        let conditions = self.conditions();
        let any = |status: ConditionStatus| conditions.iter().any(|c| c.status == status);
        if any(ConditionStatus::Open) || any(ConditionStatus::Edited) {
            return Action::Repair;
        }
        if any(ConditionStatus::SelfVerified) {
            return Action::Close;
        }
        if any(ConditionStatus::WithdrawalProposed) {
            return Action::SecondReview;
        }
        if !self.checks_pass_now() || !self.stale().documents.is_empty() {
            return Action::Close;
        }
        if !has("acceptance.json") {
            return Action::Accept;
        }
        Action::Certify
    }

    /// The version the Coach last tailored, if any.
    fn coached(&self) -> Option<u32> {
        self.read(COACHED)
            .and_then(|b| serde_json::from_slice::<Coaching>(&b).ok())
            .map(|c| c.version)
    }

    /// How many admissions in a row found the recorded runs don't replay.
    fn replay_refusals(&self) -> u32 {
        self.read("admission-refused.json")
            .and_then(|b| serde_json::from_slice::<Refusal>(&b).ok())
            .map_or(0, |r| r.replay_refusals)
    }

    /// Commits a step's outcome; an outcome that doesn't fit the next action is refused.
    pub fn apply(&mut self, outcome: StepOutcome) -> Result<(), PackageError> {
        self.apply_until(outcome, CommitStage::Done)
    }

    /// Applies an outcome but stops its commit at a stage; tests use it to stand in for a crash mid-step.
    pub fn apply_until(
        &mut self,
        outcome: StepOutcome,
        stop_after: CommitStage,
    ) -> Result<(), PackageError> {
        let action = self.next_action();
        let mut next = self.state.clone();
        let mut writes: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        match (&action, outcome) {
            (Action::Plan, StepOutcome::Planned { brief }) => {
                let order = self.order();
                let number = match self.order_end() {
                    Some(parts) => {
                        if let Some(conditions) = self.read("conditions.json") {
                            writes.insert(
                                format!("orders/{}/conditions.json", order.number),
                                conditions,
                            );
                        }
                        next.index.retain(|path, _| !dropped(path, &parts));
                        order.number + 1
                    }
                    None => order.number.max(1),
                };
                let order = Order {
                    schema: SCHEMA,
                    number,
                    rounds: 0,
                    sessions: BTreeMap::new(),
                };
                writes.insert("order.json".to_string(), json(&order));
                writes.insert("brief.json".to_string(), brief);
            }
            (Action::WriteCode, StepOutcome::Session(session)) => {
                writes.insert("order.json".to_string(), json(&self.session_used(CODE)));
                let code: BTreeMap<String, Vec<u8>> = session
                    .files
                    .into_iter()
                    .filter(|(path, _)| path.starts_with("code/"))
                    .collect();
                if !code.is_empty() {
                    next.index
                        .retain(|path, _| !path.starts_with("code/") && !path.starts_with("runs/"));
                    writes.extend(code);
                }
            }
            (Action::Record, StepOutcome::Recorded(recordings)) => {
                if recordings.runs.is_empty() {
                    return Err(rejected(&action, "no run was recorded"));
                }
                next.index.retain(|path, _| !path.starts_with("runs/"));
                let mut made = Vec::new();
                for (id, run) in recordings.runs {
                    let path = format!("runs/{id}.json");
                    made.push((path.clone(), self.inputs_of(&path)));
                    writes.insert(path, run);
                }
                writes.insert("made.json".to_string(), json(&self.made_now(&made)));
            }
            (Action::WriteDocument(kind), StepOutcome::Session(mut session)) => {
                writes.insert("order.json".to_string(), json(&self.session_used(kind)));
                let path = draft(kind);
                if let Some(text) = session.files.remove(&path) {
                    let made = [(path.clone(), self.inputs_of(&path))];
                    writes.insert("made.json".to_string(), json(&self.made_now(&made)));
                    writes.insert(path, text);
                }
            }
            (Action::Coach, StepOutcome::Session(mut session)) => {
                let mut after = self.state.index.clone();
                let mut handed = Vec::new();
                for path in DOCUMENTS.map(draft) {
                    if let Some(text) = session
                        .files
                        .remove(&path)
                        .filter(|_| after.contains_key(&path))
                    {
                        after.insert(path.clone(), files::FileHash::of(&text).to_string());
                        writes.insert(path.clone(), text);
                        handed.push(path);
                    }
                }
                let made: Vec<_> = handed
                    .into_iter()
                    .map(|path| {
                        let inputs = crate::stale::inputs_in(&after, &path);
                        (path, inputs)
                    })
                    .collect();
                if !made.is_empty() {
                    writes.insert("made.json".to_string(), json(&self.made_now(&made)));
                }
                let coached = Coaching {
                    schema: SCHEMA,
                    version: self.state.version + 1,
                };
                writes.insert(COACHED.to_string(), json(&coached));
            }
            (Action::Examine, StepOutcome::Examined(examination)) => {
                let judged = self.state.index.clone();
                for (name, report) in examination.reports {
                    writes.insert(format!("checks/{name}.json"), report);
                }
                if !examination.report.is_empty() {
                    writes.insert(REPORT.to_string(), examination.report);
                }
                writes.insert(
                    "review/findings.json".to_string(),
                    json(&ReviewFindings {
                        schema: SCHEMA,
                        findings: examination.findings,
                    }),
                );
                writes.insert("examination.json".to_string(), json(&hashes(judged)));
                if !examination.reviewer.is_empty() {
                    writes.insert(
                        REVIEWER.to_string(),
                        json(&ReviewerSession::new(examination.reviewer)),
                    );
                }
            }
            (Action::Merge, StepOutcome::Merged) => {
                writes.insert("conditions.json".to_string(), json(&self.merged()));
                writes.extend(self.base_writes());
            }
            (Action::Repair, StepOutcome::Repaired(repair)) => {
                let mut order = self.order();
                order.rounds += 1;
                let handed_in: Vec<String> = repair
                    .files
                    .keys()
                    .filter(|path| {
                        path.starts_with("drafts/") && self.state.index.contains_key(*path)
                    })
                    .cloned()
                    .collect();
                let (changed, mut conditions) = self.repaired(repair);
                cap(&mut conditions.conditions, order.rounds);
                let mut after = self.state.index.clone();
                for (path, bytes) in &changed {
                    after.insert(path.clone(), files::FileHash::of(bytes).to_string());
                }
                let made: Vec<_> = handed_in
                    .iter()
                    .chain(changed.keys().filter(|path| path.starts_with("drafts/")))
                    .map(|path| (path.clone(), crate::stale::inputs_in(&after, path)))
                    .collect();
                if !made.is_empty() {
                    writes.insert("made.json".to_string(), json(&self.made_now(&made)));
                }
                writes.extend(changed);
                writes.insert("conditions.json".to_string(), json(&conditions));
                writes.insert("order.json".to_string(), json(&order));
            }
            (Action::Close, StepOutcome::Closed(closure)) => {
                let mut conditions = self.closed(&closure);
                cap(&mut conditions.conditions, self.order().rounds);
                for (name, report) in closure.reports {
                    writes.insert(format!("checks/{name}.json"), report);
                }
                if !closure.report.is_empty() {
                    writes.insert(REPORT.to_string(), closure.report);
                }
                if !closure.reviewer.is_empty() {
                    writes.insert(
                        REVIEWER.to_string(),
                        json(&ReviewerSession::new(closure.reviewer)),
                    );
                }
                writes.insert("conditions.json".to_string(), json(&conditions));
                writes.extend(self.base_writes());
            }
            (Action::SecondReview, StepOutcome::SecondReviewed(opinions)) => {
                let mut conditions = self.second_reviewed(&opinions);
                cap(&mut conditions.conditions, self.order().rounds);
                writes.insert("conditions.json".to_string(), json(&conditions));
            }
            (Action::Resume, StepOutcome::Resumed) => {
                let (resumed, carried) = self.resumed();
                next = resumed;
                writes.extend(carried);
            }
            (Action::Fault(reason), StepOutcome::Faulted) => {
                let record = self.new_pause(PauseKind::EngineFault, reason, &action);
                writes.insert("pause.json".to_string(), json(&record));
                next.phase = Phase::Paused;
            }
            (Action::Accept, StepOutcome::Accepted) => {
                writes.insert(
                    "acceptance.json".to_string(),
                    json(&hashes(self.state.index.clone())),
                );
            }
            (Action::Certify, StepOutcome::Certified { page }) => {
                let page = page.into_bytes();
                let mut files = self.state.index.clone();
                files.insert(
                    "page/page.html".to_string(),
                    files::FileHash::of(&page).to_string(),
                );
                writes.insert("page/page.html".to_string(), page);
                let certificate = Certificate {
                    schema: SCHEMA,
                    package: next.package.clone(),
                    files,
                    checks: self.current_checks(),
                    previous: self.previous.clone(),
                    evidence: self.evidence.clone().unwrap_or_default(),
                };
                writes.insert("certificate.json".to_string(), json(&certificate));
                next.phase = Phase::Ready;
            }
            (Action::Admit, StepOutcome::Admission(facts)) => match self.admission(&facts) {
                Admission::Admitted => {
                    writes.insert(
                        "admission.json".to_string(),
                        json(&hashes(self.state.index.clone())),
                    );
                }
                Admission::Refused(stale) => {
                    let named = |name: &str| stale.iter().any(|s| s == name);
                    next.phase = Phase::Preparing;
                    next.index.retain(|path, _| {
                        let redo = path == "certificate.json"
                            || path == "acceptance.json"
                            || path == "admission.json"
                            || (named(admission::PREVIOUS) && path == "brief.json")
                            || (named(admission::RUNS) && path.starts_with("runs/"));
                        !redo
                    });
                    let environment: Vec<&str> = [admission::LAB, admission::DISK]
                        .into_iter()
                        .filter(|name| named(name))
                        .collect();
                    if !environment.is_empty() {
                        let reason = format!("admission found no {}", environment.join(" or "));
                        let mut record = self.new_pause(PauseKind::Automatic, &reason, &action);
                        record.from_ready = false;
                        writes.insert("pause.json".to_string(), json(&record));
                        next.phase = Phase::Paused;
                    }
                    let replay_refusals = if named(admission::LAB) {
                        self.replay_refusals()
                    } else if named(admission::RUNS) {
                        self.replay_refusals() + 1
                    } else {
                        0
                    };
                    let refusal = Refusal {
                        schema: SCHEMA,
                        stale,
                        replay_refusals,
                    };
                    writes.insert("admission-refused.json".to_string(), json(&refusal));
                }
            },
            (
                Action::Commit,
                StepOutcome::Committed {
                    at_unix,
                    tailor_minutes,
                },
            ) => {
                let record = self
                    .read("commit.json")
                    .and_then(|b| serde_json::from_slice::<CommitRecord>(&b).ok())
                    .unwrap_or(CommitRecord {
                        schema: SCHEMA,
                        at_unix,
                        deadline_unix: at_unix.saturating_add(tailor_minutes * 60),
                    });
                next.phase = Phase::Committed;
                writes.insert("commit.json".to_string(), json(&record));
                writes.extend(self.prewrite_delivery(&action)?);
                let pending = format!("delivered/v{}.pending", self.state.version + 1);
                writes.extend(self.publication_files(&next, &writes, &pending));
            }
            (Action::StartTailoring(number), StepOutcome::TailoringStarted) => {
                let mut record = self.tailoring();
                record.attempts.push(Attempt {
                    number: *number,
                    result: None,
                });
                writes.insert("tailoring.json".to_string(), json(&record));
                let pending = self.newest_pending(&record);
                writes.extend(self.publication_files(&next, &writes, &pending));
            }
            (Action::Tailor(number), StepOutcome::Tailored(tailoring)) => {
                let mut record = self.tailoring();
                let result = match &tailoring {
                    Tailoring::NoChange => tailor::NO_CHANGE,
                    Tailoring::Dead => tailor::DEAD,
                    Tailoring::Changed(version) => match self.tailored_writes(*number, version) {
                        Some(tailored) => {
                            writes.extend(tailored);
                            record.newest = Some(*number);
                            tailor::CHANGED
                        }
                        None => tailor::DROPPED,
                    },
                };
                for attempt in &mut record.attempts {
                    if attempt.number == *number {
                        attempt.result = Some(result.to_string());
                    }
                }
                writes.insert("tailoring.json".to_string(), json(&record));
                let pending = self.newest_pending(&record);
                writes.extend(self.publication_files(&next, &writes, &pending));
            }
            (Action::Deliver, StepOutcome::Delivered) => {
                for path in self.state.index.keys() {
                    if path.starts_with("delivered/") && self.read(path).is_none() {
                        return Err(rejected(
                            &action,
                            &format!("{path} no longer matches its hash"),
                        ));
                    }
                }
                return self.publish_until(stop_after);
            }
            (_, outcome) => return Err(rejected(&action, &format!("{outcome:?}"))),
        }
        self.commit_until(&writes, next, stop_after)
    }

    /// The certified version as delivered/vN.pending, its current mark and the reserve, all pre-written at commit.
    fn prewrite_delivery(
        &self,
        action: &Action,
    ) -> Result<BTreeMap<String, Vec<u8>>, PackageError> {
        let version = self.state.version + 1;
        let mut writes = BTreeMap::new();
        for kind in DOCUMENTS {
            let text = self
                .read(&draft(kind))
                .ok_or_else(|| rejected(action, "a certified document is gone"))?;
            writes.insert(format!("delivered/v{version}.pending/{kind}.md"), text);
        }
        let page = self
            .read("page/page.html")
            .ok_or_else(|| rejected(action, "the certified page is gone"))?;
        writes.insert(format!("delivered/v{version}.pending/page.html"), page);
        writes.insert(
            "delivered/current.pending".to_string(),
            format!("v{version}\n").into_bytes(),
        );
        writes.insert(
            store::RESERVE.to_string(),
            vec![0; usize::try_from(RESERVE_BYTES).unwrap_or(0)],
        );
        Ok(writes)
    }

    /// The publication journal and next state.json that deliver this pending folder; every step after commit writes them again.
    pub(crate) fn publication_files(
        &self,
        next: &crate::State,
        writes: &BTreeMap<String, Vec<u8>>,
        pending: &str,
    ) -> BTreeMap<String, Vec<u8>> {
        let version = self.state.version + 1;
        let mut index = next.index.clone();
        for (path, bytes) in writes {
            index.insert(path.clone(), files::FileHash::of(bytes).to_string());
        }
        let delivered = format!("delivered/v{version}");
        let mut published = next.clone();
        published.index = index
            .into_iter()
            .filter_map(|(path, hash)| {
                if let Some(name) = path.strip_prefix(&format!("{pending}/")) {
                    Some((format!("{delivered}/{name}"), hash))
                } else if path == "delivered/current.pending" {
                    Some(("delivered/current".to_string(), hash))
                } else if path.contains(".pending")
                    || [store::PUBLICATION, store::NEXT_STATE, store::RESERVE]
                        .contains(&path.as_str())
                {
                    None
                } else {
                    Some((path, hash))
                }
            })
            .collect();
        published.version = version;
        published.phase = Phase::Delivered;
        published.step = self.state.step + 2;
        let publication = store::Publication {
            schema: SCHEMA,
            moves: vec![
                (pending.to_string(), delivered),
                (
                    "delivered/current.pending".to_string(),
                    "delivered/current".to_string(),
                ),
            ],
        };
        BTreeMap::from([
            (store::PUBLICATION.to_string(), json(&publication)),
            (
                store::NEXT_STATE.to_string(),
                store::state_bytes(&published),
            ),
        ])
    }

    /// Row 0a: tailor while an attempt and time before the deadline remain and the Coach still proposes; else deliver.
    fn after_commit(&self) -> Action {
        if !self.time_left() {
            return Action::Deliver;
        }
        let record = self.tailoring();
        if let Some(open) = record.open() {
            return Action::Tailor(open);
        }
        let stopped = record
            .attempts
            .last()
            .is_some_and(|a| a.result.as_deref() == Some(tailor::NO_CHANGE));
        let started = u32::try_from(record.attempts.len()).unwrap_or(u32::MAX);
        if started < MAX_TAILORING && !stopped {
            return Action::StartTailoring(started + 1);
        }
        Action::Deliver
    }

    /// The running order with one more session used by this writing action.
    fn session_used(&self, part: &str) -> Order {
        let mut order = self.order();
        *order.sessions.entry(part.to_string()).or_insert(0) += 1;
        order
    }

    /// What holds now for every hash a certificate binds, read from the files' actual bytes.
    fn current(&self) -> Current {
        Current {
            files: self
                .state
                .index
                .iter()
                .filter(|(path, _)| self.read(path).is_some())
                .map(|(path, hash)| (path.clone(), hash.clone()))
                .collect(),
            checks: self.current_checks(),
            previous: self.previous.clone(),
            evidence: self.evidence.clone(),
        }
    }

    /// Admission's rule over the certificate, what holds now, and the facts the engine gathered.
    pub fn admission(&self, facts: &AdmissionFacts) -> Admission {
        match self
            .read("certificate.json")
            .and_then(|b| serde_json::from_slice::<Certificate>(&b).ok())
        {
            Some(certificate) => admission::check(&certificate, &self.current(), facts),
            None => Admission::Refused(vec![format!("{}certificate.json", admission::FILE)]),
        }
    }

    /// Whether the certificate still binds exactly what holds now; Ready lasts only while it does.
    pub fn certificate_holds(&self) -> bool {
        let all = AdmissionFacts {
            lab_images_present: true,
            runs_replay: true,
            disk_has_room: true,
        };
        self.admission(&all) == Admission::Admitted
    }

    /// Sets the learner's request in any phase; a ready package then commits.
    pub fn request(&mut self) -> Result<(), PackageError> {
        if self.state.requested {
            return Ok(());
        }
        let mut next = self.state.clone();
        next.requested = true;
        self.commit(&BTreeMap::new(), next)
    }
}

fn rejected(action: &Action, why: &str) -> PackageError {
    PackageError::OutcomeRejected {
        action: format!("{action:?}"),
        why: why.to_string(),
    }
}

//! The proof report: whether each proof week was delivered as certified, with nothing open, no leak and known usage under target.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use course::{Course, PackageId};
use files::FileHash;
use serde::Deserialize;

/// A proof week's token target: package's usage target, a tenth of the repo engine's lightest week.
pub const TARGET_TOKENS: u64 = 12_000_000;
/// Past this a proof week stops the round to reshape, by the plan's stop rule.
pub const STOP_TOKENS: u64 = 24_000_000;

/// The documents a delivered version holds besides its page.
const DOCUMENTS: [&str; 3] = ["theory", "practical", "answers"];

/// The parts of state.json the report reads.
#[derive(Deserialize)]
struct State {
    phase: String,
    version: u32,
    index: BTreeMap<String, String>,
}

/// The parts of a certificate the report reads: the hashes it binds.
#[derive(Deserialize)]
struct Certificate {
    package: String,
    files: BTreeMap<String, String>,
}

/// The parts of tailoring.json the report reads: the attempt whose version is newest.
#[derive(Deserialize)]
struct Tailoring {
    newest: Option<u32>,
}

#[derive(Deserialize)]
struct Conditions {
    conditions: Vec<Condition>,
}

#[derive(Deserialize)]
struct Condition {
    number: u32,
    status: String,
}

#[derive(Deserialize)]
struct Ledger {
    entries: Vec<Entry>,
}

/// One usage entry, as package's usage ledger writes it.
#[derive(Deserialize)]
struct Entry {
    session_id: String,
    whose: String,
    role: String,
    input_tokens: u64,
    cached_input_tokens: u64,
    output_tokens: u64,
    state: String,
}

/// One week's results, read from its committed files without changing them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeekReport {
    pub week: String,
    pub phase: String,
    pub version: u32,
    /// None when the delivered files match their certificate, else why not.
    pub certificate: Option<String>,
    pub open_conditions: Vec<String>,
    /// The indexed records that are missing, changed since their commit, or unreadable.
    pub damaged: Vec<String>,
    /// The jobs scanned, or why the scan didn't pass.
    pub leak_scan: Result<usize, String>,
    pub tokens: u64,
    pub helper_tokens: u64,
    pub tokens_by_role: BTreeMap<String, u64>,
    pub pending: Vec<String>,
    pub unknown: Vec<String>,
}

/// A week's committed files: each one read only while its bytes match state.json's hash.
struct Committed {
    dir: PathBuf,
    state: Option<State>,
}

impl Committed {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        let hash = self.state.as_ref()?.index.get(path)?;
        let bytes = fs::read(self.dir.join(path)).ok()?;
        (FileHash::of(&bytes).as_str() == hash).then_some(bytes)
    }

    fn json<T: for<'de> Deserialize<'de>>(&self, path: &str) -> Option<T> {
        serde_json::from_slice(&self.read(path)?).ok()
    }

    /// A record state.json indexes, read whole, or why it can't be; None when the week has no such record.
    fn record<T: for<'de> Deserialize<'de>>(&self, path: &str) -> Result<Option<T>, String> {
        if !self
            .state
            .as_ref()
            .is_some_and(|s| s.index.contains_key(path))
        {
            return Ok(None);
        }
        self.json(path)
            .map(Some)
            .ok_or_else(|| format!("{path} is missing or changed since it was committed"))
    }
}

/// Reads one week's report from the course, holding no lock and writing nothing.
pub fn report(course: &Course, week: &PackageId) -> WeekReport {
    let dir = course.dir().join("packages").join(week.as_str());
    let state = fs::read(dir.join("state.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<State>(&b).ok());
    let (phase, version) = state.as_ref().map_or(("not started".to_string(), 0), |s| {
        (s.phase.clone(), s.version)
    });
    let files = Committed { dir, state };
    let mut damaged = Vec::new();
    let open_conditions = files
        .record::<Conditions>("conditions.json")
        .unwrap_or_else(|why| {
            damaged.push(why);
            None
        })
        .map(|c| c.conditions)
        .unwrap_or_default()
        .into_iter()
        .filter(|c| !["closed", "withdrawn"].contains(&c.status.as_str()))
        .map(|c| format!("C{}", c.number))
        .collect();
    let ledger = files
        .record::<Ledger>("usage.json")
        .unwrap_or_else(|why| {
            damaged.push(why);
            None
        })
        .map(|l| l.entries)
        .unwrap_or_default();
    let tokens = |e: &Entry| e.input_tokens + e.cached_input_tokens + e.output_tokens;
    let mut tokens_by_role = BTreeMap::new();
    for entry in &ledger {
        *tokens_by_role.entry(entry.role.clone()).or_insert(0) += tokens(entry);
    }
    let settled = |job: &str, whose: &str| {
        ledger.iter().any(|e| {
            e.session_id == job
                && e.whose == whose
                && ["known", "unknown"].contains(&e.state.as_str())
        })
    };
    let mut pending: BTreeSet<String> = ledger
        .iter()
        .filter(|e| e.state == "pending")
        .map(|e| e.session_id.clone())
        .collect();
    for job in agents::taken_jobs(course.dir(), week.as_str()) {
        if !settled(&job.job_id, "helper") || !settled(&job.job_id, "window") {
            pending.insert(job.job_id);
        }
    }
    let unknown: BTreeSet<String> = ledger
        .iter()
        .filter(|e| e.state == "unknown")
        .map(|e| e.session_id.clone())
        .collect();
    WeekReport {
        week: week.to_string(),
        certificate: certificate(&files, week, version),
        leak_scan: leak_scan(
            course,
            week,
            &ledger.iter().map(|e| e.session_id.clone()).collect(),
        ),
        phase,
        version,
        open_conditions,
        damaged,
        tokens: ledger.iter().map(tokens).sum(),
        helper_tokens: ledger
            .iter()
            .filter(|e| e.whose == "helper")
            .map(tokens)
            .sum(),
        tokens_by_role,
        pending: pending.into_iter().collect(),
        unknown: unknown.into_iter().collect(),
    }
}

/// Why the delivered version's files don't match the certificate it was delivered with, if they don't.
fn certificate(files: &Committed, week: &PackageId, version: u32) -> Option<String> {
    if files.read("delivered/current") != Some(format!("v{version}\n").into_bytes()) {
        return Some(format!("delivered/current doesn't name v{version}"));
    }
    let path = match files
        .json::<Tailoring>("tailoring.json")
        .and_then(|t| t.newest)
    {
        Some(attempt) => format!("tailoring/a{attempt}/certificate.json"),
        None => "certificate.json".to_string(),
    };
    let Some(bound) = files.json::<Certificate>(&path) else {
        return Some(format!(
            "{path} is missing or changed since it was committed"
        ));
    };
    if bound.package != week.as_str() {
        return Some(format!("{path} certifies {}", bound.package));
    }
    let delivered = DOCUMENTS
        .iter()
        .map(|kind| (format!("{kind}.md"), format!("drafts/{kind}.md")))
        .chain([("page.html".to_string(), "page/page.html".to_string())]);
    let differ: Vec<String> = delivered
        .filter(|(name, source)| {
            let shipped = files.read(&format!("delivered/v{version}/{name}"));
            shipped.map(|b| FileHash::of(&b).to_string()).as_ref() != bound.files.get(source)
        })
        .map(|(name, _)| name)
        .collect();
    (!differ.is_empty()).then(|| {
        format!(
            "its delivered files don't match its certificate: {}",
            differ.join(", ")
        )
    })
}

/// The jobs whose inputs passed the leak scan for this week, or why the scan didn't pass; each job the usage ledger names needs one.
fn leak_scan(course: &Course, week: &PackageId, jobs: &BTreeSet<String>) -> Result<usize, String> {
    if !course.settings().proof {
        return Err("the course isn't a proof course, so no job was scanned".to_string());
    }
    let manifests = agents::session_manifests(course.dir(), week.as_str());
    let unscanned: BTreeSet<&str> = manifests
        .iter()
        .filter(|(_, bytes)| {
            serde_json::from_slice::<agents::InputManifest>(bytes)
                .ok()
                .and_then(|m| m.leak_scan)
                .is_none_or(|scan| !scan.week.eq_ignore_ascii_case(week.as_str()))
        })
        .map(|(job, _)| job.as_str())
        .chain(
            jobs.iter()
                .filter(|job| !manifests.contains_key(*job))
                .map(String::as_str),
        )
        .collect();
    if !unscanned.is_empty() {
        let unscanned: Vec<&str> = unscanned.into_iter().collect();
        return Err(format!(
            "no passing scan for {week} in {}",
            unscanned.join(", ")
        ));
    }
    if manifests.is_empty() {
        return Err("no job's inputs were scanned".to_string());
    }
    Ok(manifests.len())
}

/// A token count with thousands separators.
fn count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

impl WeekReport {
    /// Every reason the week fails the proof; empty when it passes.
    pub fn failures(&self) -> Vec<String> {
        let mut failures = Vec::new();
        if self.phase != "delivered" {
            failures.push(format!("it is {}, not delivered", self.phase));
        }
        failures.extend(self.certificate.clone());
        failures.extend(self.damaged.clone());
        if !self.open_conditions.is_empty() {
            failures.push(format!(
                "conditions are still open: {}",
                self.open_conditions.join(", ")
            ));
        }
        if let Err(why) = &self.leak_scan {
            failures.push(format!("its leak scan didn't pass: {why}"));
        }
        if self.tokens > TARGET_TOKENS {
            failures.push(format!(
                "it used {} tokens, past the target of {}",
                count(self.tokens),
                count(TARGET_TOKENS)
            ));
        }
        if self.tokens > STOP_TOKENS {
            failures.push(format!(
                "it passed the 24 million stop rule ({} tokens): stop the round and reshape",
                count(STOP_TOKENS)
            ));
        }
        if !self.pending.is_empty() {
            failures.push(format!(
                "usage is still pending for {}; start the week again once its windows close, so forge reads it",
                self.pending.join(", ")
            ));
        }
        if !self.unknown.is_empty() {
            failures.push(format!("usage is unknown for {}", self.unknown.join(", ")));
        }
        failures
    }
}

impl fmt::Display for WeekReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let failures = self.failures();
        let verdict = if failures.is_empty() {
            "passes"
        } else {
            "fails"
        };
        writeln!(f, "{} {verdict}", self.week)?;
        writeln!(f, "  phase {}, version {}", self.phase, self.version)?;
        writeln!(
            f,
            "  certificate: {}",
            self.certificate.as_deref().unwrap_or("holds")
        )?;
        match self.open_conditions.as_slice() {
            [] => writeln!(f, "  conditions: none open")?,
            open => writeln!(f, "  conditions: open {}", open.join(", "))?,
        }
        match &self.leak_scan {
            Ok(jobs) => writeln!(f, "  leak scan: passed for {jobs} jobs")?,
            Err(why) => writeln!(f, "  leak scan: {why}")?,
        }
        writeln!(
            f,
            "  tokens: {} of {} (helpers {}, windows {})",
            count(self.tokens),
            count(TARGET_TOKENS),
            count(self.helper_tokens),
            count(self.tokens - self.helper_tokens)
        )?;
        for (role, tokens) in &self.tokens_by_role {
            writeln!(f, "    {role} {}", count(*tokens))?;
        }
        for why in failures {
            writeln!(f, "  fails: {why}")?;
        }
        Ok(())
    }
}

/// The course folder the command names, or FORGE_COURSE_DIR.
pub fn course_dir(named: Option<&Path>) -> Option<PathBuf> {
    named
        .map(Path::to_path_buf)
        .or_else(|| std::env::var_os("FORGE_COURSE_DIR").map(PathBuf::from))
}

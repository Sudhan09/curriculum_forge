//! Calibration against Sol: judge jobs for hand-marked texts, and scores that set each check's mode (goal 32).

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use checks::{CheckInputs, CheckRecord, Mode};
use course::{Course, PackageId};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Why calibration stopped.
#[derive(Debug)]
pub struct CalibrateError(pub String);

impl fmt::Display for CalibrateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CalibrateError {}

fn fail(path: &Path, why: impl fmt::Display) -> CalibrateError {
    CalibrateError(format!("{}: {why}", path.display()))
}

/// One hand-marked text: its documents, the context its checks read, and for each check it was marked for, whether it breaks the rule.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkedText {
    pub schema: u32,
    /// Where the text came from, for the owner; never read by the checks or the judge.
    pub source: String,
    /// The course package the text stands in, which sets its plan, earlier weeks and later terms.
    #[serde(default)]
    pub package: Option<String>,
    /// Theory, Practical or Answers text, by kind.
    pub documents: BTreeMap<String, String>,
    /// The replay report for these documents, when a check needs one.
    #[serde(default)]
    pub report: Option<Value>,
    /// By check name: true when the text breaks the check's rule.
    pub marks: BTreeMap<String, bool>,
}

/// Sol's saved reply to one judge job, with when it started and finished.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedReply {
    pub model: String,
    pub effort: String,
    /// The SHA-256 of the exact job file the judge answered.
    pub job_hash: String,
    pub started_ms: u64,
    pub finished_ms: u64,
    pub reply: Verdicts,
}

/// A judge's answer: by check name, true when the text breaks the rule.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Verdicts {
    pub verdicts: BTreeMap<String, bool>,
}

/// The calibration folder's parts inside the private folder.
const TEXTS: &str = "calibration/texts";
const JOBS: &str = "calibration/jobs";
const REPLIES: &str = "calibration/replies";

/// Each hand-marked text by its id, the file's name without .json, with the file's bytes.
fn texts(private: &Path) -> Result<BTreeMap<String, (MarkedText, Vec<u8>)>, CalibrateError> {
    let folder = private.join(TEXTS);
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(&folder).map_err(|e| fail(&folder, e))? {
        let path = entry.map_err(|e| fail(&folder, e))?.path();
        let Some(id) = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_suffix(".json"))
        else {
            continue;
        };
        let bytes = fs::read(&path).map_err(|e| fail(&path, e))?;
        let text: MarkedText = serde_json::from_slice(&bytes).map_err(|e| fail(&path, e))?;
        if text.schema != 1 {
            return Err(fail(&path, "schema must be 1"));
        }
        let known = checks::rules();
        if let Some(name) = text
            .marks
            .keys()
            .find(|m| !known.iter().any(|(c, _)| c == *m))
        {
            return Err(fail(
                &path,
                format!("marks a check that doesn't exist: {name}"),
            ));
        }
        found.insert(id.to_string(), (text, bytes));
    }
    Ok(found)
}

/// The inputs every check reads for one text.
fn inputs(course: &Course, text: &MarkedText) -> Result<CheckInputs, CalibrateError> {
    let files: BTreeMap<String, Vec<u8>> = text
        .documents
        .iter()
        .map(|(kind, body)| (format!("drafts/{kind}.md"), body.as_bytes().to_vec()))
        .collect();
    let base = match &text.package {
        Some(id) => {
            let id = PackageId::parse(course, id)
                .map_err(|e| CalibrateError(format!("package {id}: {e}")))?;
            CheckInputs::for_package(course, &id, files)
        }
        None => CheckInputs::new(course, files),
    };
    let report = text
        .report
        .as_ref()
        .map(|r| serde_json::to_vec(r).unwrap_or_default())
        .unwrap_or_default();
    Ok(base.with_report(report))
}

/// The brief for one text: every rule, the context the checks read, the documents, and how to answer.
fn brief(inputs: &CheckInputs) -> String {
    let rules: String = checks::rules()
        .iter()
        .map(|(name, rule)| format!("- {name}: {rule}\n"))
        .collect();
    let context = json!({
        "line_targets": inputs.line_targets,
        "week_plan": inputs.plan,
        "proof_course": inputs.proof,
        "terms_later_weeks_teach": inputs.later_terms,
        "tone_lint": inputs.tone_lint,
        "calendars": inputs.calendars,
        "earlier_documents_headings": inputs.earlier,
        "replay_report": serde_json::from_slice::<Value>(&inputs.report).ok(),
    });
    let documents: String = inputs
        .files
        .iter()
        .map(|(path, bytes)| {
            format!(
                "\n<document path=\"{path}\">\n{}\n</document>\n",
                String::from_utf8_lossy(bytes)
            )
        })
        .collect();
    format!(
        "Judge the documents below against each rule. For each rule, answer true when the documents break it and \
         false when they don't. Use only the rule, the context and the documents. Reply with JSON only, matching the \
         reply schema.\n\nRules:\n{rules}\nContext:\n{}\n\nDocuments:{documents}",
        serde_json::to_string_pretty(&context).unwrap_or_default()
    )
}

/// The reply a judge job asks for: one verdict per rule.
fn reply_schema() -> Value {
    let names: Vec<&str> = checks::rules().iter().map(|(name, _)| *name).collect();
    let properties: serde_json::Map<String, Value> = names
        .iter()
        .map(|name| ((*name).to_string(), json!({"type": "boolean"})))
        .collect();
    json!({
        "type": "object",
        "properties": {"verdicts": {
            "type": "object",
            "properties": properties,
            "required": names,
            "additionalProperties": false
        }},
        "required": ["verdicts"],
        "additionalProperties": false
    })
}

/// One text's judge job, as the bytes prepare writes and a saved reply's job hash names.
fn job(course: &Course, id: &str, text: &MarkedText) -> Result<Vec<u8>, CalibrateError> {
    let job = json!({
        "schema": 1,
        "text": id,
        "brief": brief(&inputs(course, text)?),
        "reply_schema": reply_schema(),
    });
    Ok(serde_json::to_vec_pretty(&job).unwrap_or_default())
}

/// The SHA-256 of some bytes, in hex.
pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Writes one judge job per hand-marked text into the private folder's calibration/jobs, and says how many.
pub fn prepare(private: &Path, course: &Course) -> Result<usize, CalibrateError> {
    let texts = texts(private)?;
    let jobs = private.join(JOBS);
    fs::create_dir_all(&jobs).map_err(|e| fail(&jobs, e))?;
    for (id, (text, _)) in &texts {
        let path = jobs.join(format!("{id}.json"));
        fs::write(&path, job(course, id, text)?).map_err(|e| fail(&path, e))?;
    }
    Ok(texts.len())
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ModesFile {
    schema: u32,
    records: Vec<CheckRecord>,
}

/// The records modes.json holds now; none when it doesn't exist yet.
fn written_records(modes: &Path) -> Result<Vec<CheckRecord>, CalibrateError> {
    let Ok(bytes) = fs::read(modes) else {
        return Ok(Vec::new());
    };
    let file: ModesFile = serde_json::from_slice(&bytes).map_err(|e| fail(modes, e))?;
    if file.schema != 1 {
        return Err(fail(modes, "schema must be 1"));
    }
    Ok(file.records)
}

/// One check's tally over the texts marked for it.
#[derive(Default)]
struct Tally {
    texts: u32,
    check_right: u32,
    sol_right: u32,
    check_micros: u128,
    sol_ms: u64,
    evidence: Sha256,
}

/// Scores Sol's saved replies and each check on the same texts, and writes the records into modes.json.
pub fn score(
    private: &Path,
    course: &Course,
    modes: &Path,
    date: &str,
) -> Result<Vec<CheckRecord>, CalibrateError> {
    let valid_date = date.len() == 10
        && date.char_indices().all(|(at, c)| {
            if at == 4 || at == 7 {
                c == '-'
            } else {
                c.is_ascii_digit()
            }
        });
    if !valid_date {
        return Err(CalibrateError(format!("the date {date} is not YYYY-MM-DD")));
    }
    let texts = texts(private)?;
    let mut tallies: BTreeMap<String, Tally> = BTreeMap::new();
    for (id, (text, text_bytes)) in &texts {
        let path: PathBuf = private.join(REPLIES).join(format!("{id}.json"));
        let reply_bytes = fs::read(&path).map_err(|e| fail(&path, e))?;
        let saved: SavedReply = serde_json::from_slice(&reply_bytes).map_err(|e| fail(&path, e))?;
        if saved.finished_ms < saved.started_ms {
            return Err(fail(&path, "it finished before it started"));
        }
        if (saved.model.as_str(), saved.effort.as_str()) != (checks::SOL_MODEL, checks::SOL_EFFORT)
        {
            return Err(fail(
                &path,
                format!(
                    "the judge must be {} at {}",
                    checks::SOL_MODEL,
                    checks::SOL_EFFORT
                ),
            ));
        }
        let job = job(course, id, text)?;
        if saved.job_hash != sha256(&job) {
            return Err(fail(
                &path,
                "it answers another job than the text and course make now; prepare and judge it again",
            ));
        }
        let inputs = inputs(course, text)?;
        for (check, marked) in &text.marks {
            let Some((breaks, took)) = checks::run_timed(check, &inputs) else {
                continue;
            };
            let Some(sol) = saved.reply.verdicts.get(check) else {
                return Err(fail(&path, format!("no verdict for {check}")));
            };
            let tally = tallies.entry(check.clone()).or_default();
            tally.texts += 1;
            tally.check_right += u32::from(breaks == *marked);
            tally.sol_right += u32::from(sol == marked);
            tally.check_micros += took.as_micros();
            tally.sol_ms += saved.finished_ms - saved.started_ms;
            tally.evidence.update(text_bytes);
            tally.evidence.update(&job);
            tally.evidence.update(&reply_bytes);
        }
    }
    let hashes = checks::implementation_hashes();
    let mut records: BTreeMap<String, CheckRecord> = written_records(modes)?
        .into_iter()
        .filter(|r| hashes.contains_key(&r.check))
        .map(|r| (r.check.clone(), r))
        .collect();
    for record in checks::list() {
        records.entry(record.check.clone()).or_insert(record);
    }
    for (check, tally) in tallies {
        let check_ms = u64::try_from(tally.check_micros.div_ceil(1000)).unwrap_or(u64::MAX);
        let mut record = CheckRecord {
            check: check.clone(),
            mode: Mode::Judging,
            implementation_hash: hashes.get(&check).cloned().unwrap_or_default(),
            texts: tally.texts,
            check_right: tally.check_right,
            sol_right: tally.sol_right,
            check_ms,
            sol_ms: tally.sol_ms,
            sol_model: checks::SOL_MODEL.to_string(),
            sol_effort: checks::SOL_EFFORT.to_string(),
            date: date.to_string(),
            evidence_hash: tally
                .evidence
                .finalize()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
        };
        if !record.beats_sol(&record.implementation_hash) {
            record.mode = Mode::Shadow;
        }
        records.insert(check, record);
    }
    let file = ModesFile {
        schema: 1,
        records: records.into_values().collect(),
    };
    let mut bytes = serde_json::to_vec_pretty(&file).unwrap_or_default();
    bytes.push(b'\n');
    fs::write(modes, bytes).map_err(|e| fail(modes, e))?;
    Ok(file.records)
}

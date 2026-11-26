//! Defines the recorded run, reads it, and finds values in it.

use std::collections::BTreeMap;
use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Digest;

/// The schema number of a recorded run in round 1.
pub const SCHEMA: u32 = 1;

/// The largest whole number a page's script reads exactly, 2^53 - 1.
pub const EXACT: u64 = (1 << 53) - 1;

/// A recording that is missing, corrupt or in an unknown shape.
#[derive(Debug)]
pub struct BadRecording(pub String);

impl fmt::Display for BadRecording {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad recording: {}", self.0)
    }
}

impl std::error::Error for BadRecording {}

/// What happened at one step of a run, as the recorder saw it; suspend is a pause at a yield or await, unwind an exit by exception.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    Call,
    Line,
    Return,
    Exception,
    Suspend,
    Resume,
    Unwind,
    TaskStart,
    TaskWait,
    TaskResume,
    TaskEnd,
}

/// One step of a run: the event, where it happened, and the values seen there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub event: Event,
    /// The step's file, relative to the entry script's folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    pub line: u32,
    /// The function's qualified name, such as Breaker.call.
    pub function: String,
    /// The call the step belongs to, numbered from 1 in the order calls start; a resumed call keeps its number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub call: Option<u64>,
    /// The async task's name, on steps inside a task.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    /// The async task's number, which tells apart tasks with one name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_id: Option<u64>,
    /// Seconds since the run started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exception: Option<String>,
    /// The value a return step hands back; absent when it was None.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub returned: Option<Value>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub values: BTreeMap<String, Value>,
}

impl Step {
    /// Reads the recorder's output: one JSON step per line, in time order.
    pub fn parse_lines(bytes: &[u8]) -> Result<Vec<Step>, BadRecording> {
        let text = std::str::from_utf8(bytes).map_err(|e| BadRecording(e.to_string()))?;
        text.lines()
            .enumerate()
            .filter(|(_, line)| !line.trim().is_empty())
            .map(|(n, line)| {
                if let Some(number) = large_number(line) {
                    return Err(BadRecording(format!(
                        "line {}: the whole number {number} is past {EXACT}, which a picture can't read exactly",
                        n + 1
                    )));
                }
                serde_json::from_str(line).map_err(|e| BadRecording(format!("line {}: {e}", n + 1)))
            })
            .collect()
    }
}

/// One lab service a run starts: its image and the hash of the seed data it starts from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ServiceInput {
    pub image: String,
    pub seed: String,
}

/// Every declared input of one run; the same inputs always give the same RecordingId.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct RecordingInputs {
    /// Each file of the code folder by its path, with its content hash.
    pub code: BTreeMap<String, String>,
    pub entry: String,
    pub arguments: Vec<String>,
    pub environment: BTreeMap<String, String>,
    pub image: String,
    pub services: BTreeMap<String, ServiceInput>,
    /// The recorder's content hash.
    pub recorder: String,
}

impl RecordingInputs {
    /// The RecordingId: SHA-256 hex over the inputs' JSON, whose maps are sorted.
    pub fn id(&self) -> String {
        let bytes = serde_json::to_vec(self).unwrap_or_default();
        sha2::Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
}

/// One recorded run of lesson code, with every input that made it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecordedRun {
    pub schema: u32,
    pub recording_id: String,
    pub code_file: String,
    pub code_hash: String,
    pub entry: String,
    pub image_digest: String,
    pub steps: Vec<Step>,
    pub output: String,
    pub exit_code: i32,
    pub truncated: bool,
}

fn is_hash(text: &str) -> bool {
    text.len() == 64
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

impl RecordedRun {
    /// Reads a recorded run and checks its schema number and hashes.
    pub fn parse(bytes: &[u8]) -> Result<RecordedRun, BadRecording> {
        let run: RecordedRun =
            serde_json::from_slice(bytes).map_err(|e| BadRecording(e.to_string()))?;
        if run.schema != SCHEMA {
            return Err(BadRecording(format!(
                "schema {} is not {SCHEMA}",
                run.schema
            )));
        }
        if !is_hash(&run.recording_id) || !is_hash(&run.code_hash) {
            return Err(BadRecording(
                "the recording id and code hash must be SHA-256 hex".to_string(),
            ));
        }
        Ok(run)
    }

    /// The value a name held at one step; None when that step didn't see it.
    pub fn value_at(&self, step: usize, name: &str) -> Option<&Value> {
        self.steps.get(step)?.values.get(name)
    }

    /// Whether two runs match in everything but their task step times, which vary between computers.
    pub fn replays_as(&self, other: &RecordedRun) -> bool {
        let timeless = |run: &RecordedRun| {
            let mut run = run.clone();
            run.steps.iter_mut().for_each(|step| step.time = None);
            run
        };
        timeless(self) == timeless(other)
    }

    /// What first changed between two runs of one code, step times aside, in words its writer can act on.
    pub fn difference(&self, other: &RecordedRun) -> Option<String> {
        if self.replays_as(other) {
            return None;
        }
        let place = |step: &Step| {
            let file = step.file.as_deref().unwrap_or(&self.entry);
            format!("{file} line {} in {}", step.line, step.function)
        };
        let short = |value: &Value| value.to_string().chars().take(60).collect::<String>();
        for (a, b) in self.steps.iter().zip(&other.steps) {
            if place(a) != place(b) || a.event != b.event {
                let (first, second) = (place(a), place(b));
                return Some(format!(
                    "one run reached {first} where the next reached {second}"
                ));
            }
            if let Some((name, value)) = a.values.iter().find(|(n, v)| b.values.get(*n) != Some(*v))
            {
                let next = b.values.get(name).map_or("unset".to_string(), short);
                return Some(format!(
                    "`{name}` at {} was {} in one run and {next} in the next",
                    place(a),
                    short(value)
                ));
            }
            if a.returned != b.returned || a.exception != b.exception {
                return Some(format!("what {} handed back changed", place(a)));
            }
        }
        Some(if self.steps.len() == other.steps.len() {
            "its printed output or exit code changed".to_string()
        } else {
            format!(
                "one run took {} steps and the next {}",
                self.steps.len(),
                other.steps.len()
            )
        })
    }

    /// The run as pretty JSON, the form stored in a package's runs folder.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default() + "\n"
    }
}

/// The first whole number in JSON text past EXACT, read from the text so no digit is lost.
pub fn large_number(json: &str) -> Option<String> {
    let (mut in_text, mut escaped) = (false, false);
    let mut token = String::new();
    for c in json.chars().chain([' ']) {
        if in_text {
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => in_text = false,
                _ => {}
            }
            continue;
        }
        if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E') {
            token.push(c);
            continue;
        }
        let whole = token.starts_with(|d: char| d == '-' || d.is_ascii_digit())
            && !token.contains(['.', 'e', 'E']);
        if whole
            && token
                .trim_start_matches('-')
                .parse::<u128>()
                .map_or(true, |v| v > u128::from(EXACT))
        {
            return Some(token);
        }
        token.clear();
        in_text = c == '"';
    }
    None
}

/// The recorded run's JSON Schema, as committed in schemas/recording.schema.json.
pub fn schema_json() -> String {
    serde_json::to_string_pretty(&schemars::schema_for!(RecordedRun)).unwrap_or_default() + "\n"
}

//! Each job's reply shape: the Rust types that check replies at submit_job and generate schemas/replies/.

use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::AgentJob;

/// A writing job's reply: the package paths it wrote under out/.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilesReply {
    pub files: Vec<String>,
}

/// One problem the Reviewer found, with its place, the broken rule, evidence and the fix.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewFinding {
    pub document: String,
    pub section: String,
    pub rule: String,
    pub what: String,
    pub fix: String,
    pub evidence: String,
}

/// The Reviewer's full review: every finding; an empty list means no problem.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewReply {
    pub files: Vec<String>,
    pub findings: Vec<ReviewFinding>,
}

/// A condition the repair says it fixed, or asks the Reviewer to withdraw, with the evidence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RepairMark {
    pub number: u32,
    pub evidence: String,
    /// True when no change inside the package can meet the condition, so the Reviewer is asked to withdraw it.
    #[serde(default)]
    pub withdraw: bool,
}

/// The repair's reply: the files it changed and a mark for each condition it fixed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RepairReply {
    pub files: Vec<String>,
    pub marks: Vec<RepairMark>,
}

/// The Reviewer's verdict on one condition after a repair.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Fixed,
    StillOpen,
    Withdraw,
}

/// One condition's verdict, with the evidence from the diff.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VerdictItem {
    pub number: u32,
    pub verdict: Verdict,
    pub evidence: String,
}

/// The closure's reply: a verdict per condition and any new finding the diff caused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CloseReply {
    pub files: Vec<String>,
    pub verdicts: Vec<VerdictItem>,
    pub findings: Vec<ReviewFinding>,
}

/// A second Reviewer's opinion on one proposed withdrawal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Opinion {
    pub number: u32,
    pub agrees: bool,
    pub evidence: String,
}

/// The second review's reply: one opinion per proposed withdrawal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SecondReviewReply {
    pub files: Vec<String>,
    pub opinions: Vec<Opinion>,
}

/// One change tailoring proposes, to one part of the certified package.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TailorChange {
    pub part: String,
    pub files: Vec<String>,
    pub why: String,
}

/// The tailoring Coach's reply: its changes; an empty list means no change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TailorReply {
    pub files: Vec<String>,
    pub changes: Vec<TailorChange>,
}

/// The reply shape a job's role takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Files,
    Review,
    Repair,
    Close,
    SecondReview,
    Tailor,
}

fn shape(job: AgentJob) -> Shape {
    match job {
        AgentJob::WriteCode | AgentJob::WriteDocument(_) | AgentJob::Coach => Shape::Files,
        AgentJob::Review => Shape::Review,
        AgentJob::Repair => Shape::Repair,
        AgentJob::Close => Shape::Close,
        AgentJob::SecondReview => Shape::SecondReview,
        AgentJob::Tailor => Shape::Tailor,
    }
}

fn schema_of<T: JsonSchema>() -> String {
    serde_json::to_string_pretty(&schemars::schema_for!(T)).unwrap_or_default() + "\n"
}

/// The JSON Schema of a job's reply, as committed in schemas/replies/ROLE.schema.json.
pub fn schema_json(job: AgentJob) -> String {
    match shape(job) {
        Shape::Files => schema_of::<FilesReply>(),
        Shape::Review => schema_of::<ReviewReply>(),
        Shape::Repair => schema_of::<RepairReply>(),
        Shape::Close => schema_of::<CloseReply>(),
        Shape::SecondReview => schema_of::<SecondReviewReply>(),
        Shape::Tailor => schema_of::<TailorReply>(),
    }
}

fn fits<T: DeserializeOwned>(reply: &Value) -> Result<(), String> {
    T::deserialize(reply)
        .map(|_| ())
        .map_err(|e| format!("the reply doesn't fit its schema: {e}"))
}

/// Checks each item of one list of a reply, so the error names the item that doesn't fit, such as findings[2].
fn items_fit<T: DeserializeOwned>(reply: &Value, list: &str) -> Result<(), String> {
    let items = reply.get(list).and_then(Value::as_array);
    for (at, item) in items.into_iter().flatten().enumerate() {
        T::deserialize(item)
            .map_err(|e| format!("the reply doesn't fit its schema: {list}[{at}]: {e}"))?;
    }
    Ok(())
}

/// Checks a reply against its job's Rust type; the error says what doesn't fit.
pub fn check(job: AgentJob, reply: &Value) -> Result<(), String> {
    match shape(job) {
        Shape::Files => fits::<FilesReply>(reply),
        Shape::Review => {
            items_fit::<ReviewFinding>(reply, "findings")?;
            fits::<ReviewReply>(reply)
        }
        Shape::Repair => {
            items_fit::<RepairMark>(reply, "marks")?;
            fits::<RepairReply>(reply)
        }
        Shape::Close => {
            items_fit::<VerdictItem>(reply, "verdicts")?;
            items_fit::<ReviewFinding>(reply, "findings")?;
            fits::<CloseReply>(reply)
        }
        Shape::SecondReview => {
            items_fit::<Opinion>(reply, "opinions")?;
            fits::<SecondReviewReply>(reply)
        }
        Shape::Tailor => {
            items_fit::<TailorChange>(reply, "changes")?;
            fits::<TailorReply>(reply)
        }
    }
}

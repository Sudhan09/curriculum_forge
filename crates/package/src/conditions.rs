//! Findings frozen as numbered conditions, and every move on the condition chart.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

/// A finding's id: its source, document, section and rule, never line numbers, so it survives edits.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FindingId(String);

fn part(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
}

impl FindingId {
    /// Builds the id from where the finding came from and what it is about.
    pub fn new(source: &str, document: &str, section: &str, rule: &str) -> FindingId {
        FindingId(format!(
            "{}/{}/{}/{}",
            part(source),
            part(document),
            part(section),
            part(rule)
        ))
    }

    /// The id's text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One problem, from a check or the Reviewer, with the hashes it was judged on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub id: FindingId,
    pub source: String,
    pub document: String,
    pub section: String,
    pub rule: String,
    pub what: String,
    pub fix: String,
    #[serde(default)]
    pub evidence: String,
    pub judged: BTreeMap<String, String>,
}

impl Finding {
    /// A finding whose id is built from its own source, document, section and rule.
    pub fn new(
        source: &str,
        document: &str,
        section: &str,
        rule: &str,
        what: &str,
        fix: &str,
    ) -> Finding {
        Finding {
            id: FindingId::new(source, document, section, rule),
            source: source.to_string(),
            document: document.to_string(),
            section: section.to_string(),
            rule: rule.to_string(),
            what: what.to_string(),
            fix: fix.to_string(),
            evidence: String::new(),
            judged: BTreeMap::new(),
        }
    }

    /// Whether an exact check, rather than the Reviewer, raised it.
    pub fn from_check(&self) -> bool {
        self.source != "reviewer"
    }
}

/// Where a condition stands on its chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionStatus {
    Open,
    Edited,
    SelfVerified,
    Closed,
    Rewrite,
    WithdrawalProposed,
    Withdrawn,
}

/// Who moved a condition; only the engine may record Closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Actor {
    Engine,
    Repair,
    Reviewer,
    SecondReviewer,
}

/// One status change with its evidence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConditionChange {
    pub from: ConditionStatus,
    pub to: ConditionStatus,
    pub by: Actor,
    pub evidence: String,
}

/// A frozen finding with its number, status, tries and the log of every change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub number: u32,
    pub finding: Finding,
    pub status: ConditionStatus,
    pub tries: u32,
    pub log: Vec<ConditionChange>,
}

/// A move the condition chart doesn't allow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChartError {
    pub number: u32,
    pub from: ConditionStatus,
    pub to: ConditionStatus,
    pub by: Actor,
}

impl fmt::Display for ChartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "C{} can't move from {:?} to {:?} by {:?}",
            self.number, self.from, self.to, self.by
        )
    }
}

impl std::error::Error for ChartError {}

/// The number of tries after which an open condition goes to Rewrite.
pub const MAX_TRIES: u32 = 3;

impl Condition {
    /// A newly frozen condition: Open, with no tries yet.
    pub fn open(number: u32, finding: Finding) -> Condition {
        Condition {
            number,
            finding,
            status: ConditionStatus::Open,
            tries: 0,
            log: Vec::new(),
        }
    }

    /// The condition's label, such as C3.
    pub fn label(&self) -> String {
        format!("C{}", self.number)
    }

    /// Moves the condition if the chart allows this move by this actor; Self-verified back to Open counts a try.
    pub fn move_to(
        &mut self,
        to: ConditionStatus,
        by: Actor,
        evidence: &str,
    ) -> Result<(), ChartError> {
        use Actor::{Engine, Repair, Reviewer, SecondReviewer};
        use ConditionStatus::{
            Closed, Edited, Open, Rewrite, SelfVerified, WithdrawalProposed, Withdrawn,
        };
        let allowed = matches!(
            (self.status, to, by),
            (Open, Edited, Repair)
                | (Edited, SelfVerified, Repair)
                | (SelfVerified, Closed, Engine)
                | (SelfVerified, Open, Engine)
                | (Open, Rewrite, Engine)
                | (Edited, Rewrite, Engine)
                | (Open, WithdrawalProposed, Reviewer)
                | (WithdrawalProposed, Withdrawn, SecondReviewer)
                | (WithdrawalProposed, Open, SecondReviewer)
        );
        if !allowed {
            return Err(ChartError {
                number: self.number,
                from: self.status,
                to,
                by,
            });
        }
        if self.status == SelfVerified && to == Open {
            self.tries += 1;
        }
        self.log.push(ConditionChange {
            from: self.status,
            to,
            by,
            evidence: evidence.to_string(),
        });
        self.status = to;
        Ok(())
    }

    /// Whether the condition still blocks acceptance.
    pub fn blocks(&self) -> bool {
        !matches!(
            self.status,
            ConditionStatus::Closed | ConditionStatus::Withdrawn
        )
    }
}

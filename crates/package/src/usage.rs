//! The usage ledger: one entry per job attempt's helper and one for its parent window's turns, never changed once known.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Package, PackageError, SCHEMA};

/// A week's usage target: a tenth of the repo engine's lightest week; past it the week is flagged, never stopped.
pub const USAGE_TARGET_TOKENS: u64 = 12_000_000;

/// Whose tokens an entry counts; the parent window's turns are counted apart from the helper's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Whose {
    Helper,
    Window,
}

/// Whether an entry's tokens are known yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageState {
    /// The helper's log hasn't ended; the entry may still change.
    Pending,
    Known,
    /// No tool log matches the job.
    Unknown,
}

/// One job attempt's tokens for its helper or its parent window.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UsageEntry {
    pub session_id: String,
    pub whose: Whose,
    pub role: String,
    pub tool: String,
    pub model: String,
    pub input_tokens: u64,
    pub cached_input_tokens: u64,
    pub output_tokens: u64,
    pub taken_unix: u64,
    pub handed_in_unix: Option<u64>,
    pub state: UsageState,
}

/// usage.json: every entry, by session id and whose tokens.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UsageLedger {
    pub schema: u32,
    pub entries: Vec<UsageEntry>,
}

/// The ledger's sums, with the entries still pending or unknown named apart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UsageSummary {
    pub tokens: u64,
    pub pending: usize,
    pub unknown: usize,
}

impl Package {
    /// The usage ledger; empty before the first job.
    pub fn usage_ledger(&self) -> UsageLedger {
        self.read("usage.json")
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(UsageLedger {
                schema: SCHEMA,
                entries: Vec::new(),
            })
    }

    /// Adds an entry, or fills a pending one; a known or unknown entry never changes again.
    pub fn record_usage(&mut self, entry: UsageEntry) -> Result<(), PackageError> {
        let mut ledger = self.usage_ledger();
        let same = |e: &&mut UsageEntry| e.session_id == entry.session_id && e.whose == entry.whose;
        match ledger.entries.iter_mut().find(same) {
            Some(existing) if existing.state == UsageState::Pending => *existing = entry,
            Some(_) => return Ok(()),
            None => ledger.entries.push(entry),
        }
        let mut bytes = serde_json::to_vec_pretty(&ledger).unwrap_or_default();
        bytes.push(b'\n');
        let mut next = self.state.clone();
        next.usage_steps += 1;
        self.commit(&BTreeMap::from([("usage.json".to_string(), bytes)]), next)
    }

    /// Every token the ledger knows: input, cached input and output, for helpers and windows alike.
    pub fn usage(&self) -> UsageSummary {
        let ledger = self.usage_ledger();
        let count = |state| ledger.entries.iter().filter(|e| e.state == state).count();
        UsageSummary {
            tokens: ledger
                .entries
                .iter()
                .map(|e| e.input_tokens + e.cached_input_tokens + e.output_tokens)
                .sum(),
            pending: count(UsageState::Pending),
            unknown: count(UsageState::Unknown),
        }
    }

    /// Whether the week is over its usage target: a flag for its log and status, never a stop.
    pub fn over_usage(&self, target_tokens: u64) -> bool {
        self.usage().tokens > target_tokens
    }
}

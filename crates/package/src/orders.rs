//! Orders: each pass of preparation, capped in rounds, tries and sessions; an ended order names the parts to rewrite.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::conditions::{Actor, Condition, ConditionStatus, MAX_TRIES};
use crate::flow::DOCUMENTS;
use crate::{Package, SCHEMA};

/// A package gets at most this many orders; a third that ends open is an engine fault.
pub const MAX_ORDERS: u32 = 3;

/// Repair rounds an order may use.
pub const MAX_ROUNDS: u32 = 12;

/// Sessions each writing action (the code, each document) may use in one order.
pub const MAX_SESSIONS: u32 = 3;

/// Where a recording the lab couldn't make is kept, in place of the runs.
pub const BAD_RECORDING: &str = "runs/bad-recording.json";

/// The part that names the code in an order's sessions and rewrites.
pub const CODE: &str = "code";

/// order.json: which order runs, its repair rounds, and the sessions each writing action used.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Order {
    pub schema: u32,
    pub number: u32,
    pub rounds: u32,
    pub sessions: BTreeMap<String, u32>,
}

/// What preparation has left; every counted step lowers it, and it never goes below zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Measure {
    pub orders_left: u32,
    pub rounds_left: u32,
    pub tries_left: u32,
    pub sessions_left: u32,
}

/// The part a finding's document names: the code, a document, or nothing known.
fn part_of(document: &str) -> Option<String> {
    if document == CODE || document.starts_with("code/") {
        Some(CODE.to_string())
    } else {
        DOCUMENTS
            .iter()
            .find(|kind| **kind == document)
            .map(|kind| (*kind).to_string())
    }
}

/// Whether a committed file goes when the next order rewrites these parts.
pub(crate) fn dropped(path: &str, parts: &BTreeSet<String>) -> bool {
    let judged = [
        "examination.json",
        "conditions.json",
        "acceptance.json",
        crate::flow::COACHED,
    ]
    .contains(&path)
        || ["checks/", "review/", "closure/"]
            .iter()
            .any(|prefix| path.starts_with(prefix));
    let rewritten = parts.iter().any(|part| {
        if part == CODE {
            path.starts_with("code/") || path.starts_with("runs/")
        } else {
            path == format!("drafts/{part}.md")
        }
    });
    judged || rewritten
}

/// Moves every open or edited condition to Rewrite once it used its tries or the order used its rounds.
pub(crate) fn cap(conditions: &mut [Condition], rounds: u32) {
    for c in conditions.iter_mut() {
        if !matches!(c.status, ConditionStatus::Open | ConditionStatus::Edited) {
            continue;
        }
        let why = if c.status == ConditionStatus::Open && c.tries >= MAX_TRIES {
            format!("still open after try {}", c.tries)
        } else if rounds >= MAX_ROUNDS {
            format!("still open after round {rounds}")
        } else {
            continue;
        };
        let _allowed = c.move_to(ConditionStatus::Rewrite, Actor::Engine, &why);
    }
}

impl Package {
    /// The running order; number 0 before the first plan.
    pub fn order(&self) -> Order {
        self.read("order.json")
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(Order {
                schema: SCHEMA,
                ..Order::default()
            })
    }

    pub(crate) fn sessions_used(&self, part: &str) -> u32 {
        self.order().sessions.get(part).copied().unwrap_or(0)
    }

    /// Whether a recorded run failed or can't be read; only a run that exited with 0 passes.
    pub(crate) fn runs_failed(&self) -> bool {
        self.state
            .index
            .keys()
            .filter(|path| path.starts_with("runs/"))
            .any(|path| {
                self.read(path)
                    .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                    .and_then(|run| run.get("exit_code").and_then(Value::as_i64))
                    != Some(0)
            })
    }

    /// Whether the last recording found code it couldn't run at all, such as one with no entry.
    pub(crate) fn bad_recording(&self) -> bool {
        self.state.index.contains_key(BAD_RECORDING)
    }

    pub(crate) fn has_document(&self) -> bool {
        DOCUMENTS
            .iter()
            .any(|kind| self.state.index.contains_key(&format!("drafts/{kind}.md")))
    }

    /// The parts the next order must rewrite, if this order ended: a condition in Rewrite, or a writer out of sessions.
    pub fn order_end(&self) -> Option<BTreeSet<String>> {
        let index = &self.state.index;
        let has_prefix = |prefix: &str| index.keys().any(|k| k.starts_with(prefix));
        let mut parts: BTreeSet<String> = self
            .conditions()
            .iter()
            .filter(|c| c.status == ConditionStatus::Rewrite)
            .filter_map(|c| part_of(&c.finding.document))
            .collect();
        let code_stuck = !has_prefix("code/")
            || (has_prefix("runs/")
                && self.runs_failed()
                && (!self.has_document() || self.bad_recording()));
        if self.sessions_used(CODE) >= MAX_SESSIONS && code_stuck {
            parts.insert(CODE.to_string());
        }
        for kind in DOCUMENTS {
            let missing = !index.contains_key(&format!("drafts/{kind}.md"));
            if self.sessions_used(kind) >= MAX_SESSIONS && missing {
                parts.insert(kind.to_string());
            }
        }
        let rewrite = self
            .conditions()
            .iter()
            .any(|c| c.status == ConditionStatus::Rewrite);
        (rewrite || !parts.is_empty()).then_some(parts)
    }

    /// Each part the next order rewrites, with the conditions in Rewrite that name it; None while the order runs.
    pub fn stuck_parts(&self) -> Option<BTreeMap<String, Vec<Condition>>> {
        let conditions = self.conditions();
        let named = |part: &String| -> Vec<Condition> {
            conditions
                .iter()
                .filter(|c| c.status == ConditionStatus::Rewrite)
                .filter(|c| part_of(&c.finding.document).as_ref() == Some(part))
                .cloned()
                .collect()
        };
        Some(
            self.order_end()?
                .into_iter()
                .map(|part| {
                    let stuck = named(&part);
                    (part, stuck)
                })
                .collect(),
        )
    }

    /// What preparation has left of its orders, rounds, tries and sessions.
    pub fn measure(&self) -> Measure {
        let order = self.order();
        let tries_left = self
            .conditions()
            .iter()
            .filter(|c| c.blocks() && c.status != ConditionStatus::Rewrite)
            .map(|c| MAX_TRIES.saturating_sub(c.tries))
            .sum();
        let sessions_left = std::iter::once(CODE)
            .chain(DOCUMENTS)
            .map(|part| MAX_SESSIONS.saturating_sub(self.sessions_used(part)))
            .sum();
        Measure {
            orders_left: MAX_ORDERS.saturating_sub(order.number),
            rounds_left: MAX_ROUNDS.saturating_sub(order.rounds),
            tries_left,
            sessions_left,
        }
    }
}

//! Reads one job's usage from Codex's saved session logs: its helper's turns and its parent window's.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::time::UNIX_EPOCH;

use serde_json::Value;

/// Tokens a model spent: input without its cached part, cached input, and output.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tokens {
    pub model: String,
    pub input: u64,
    pub cached_input: u64,
    pub output: u64,
}

/// What the logs say about one side of a job's usage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    Known(Tokens),
    /// The helper's log hasn't ended yet.
    Pending,
    /// No log matches the job.
    Unknown,
}

/// A job's usage: its helper's, and its parent window's turns that took or handed in the job, counted apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobUsage {
    pub helper: Reading,
    pub window: Reading,
}

/// The folders Codex saves sessions in: CODEX_HOME's, or ~/.codex's, live and archived.
pub fn codex_session_folders() -> Vec<PathBuf> {
    let home = std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".codex")));
    home.map(|h| vec![h.join("sessions"), h.join("archived_sessions")])
        .unwrap_or_default()
}

/// Whether text names the job: its id, not followed by more of a longer id.
fn names(text: &str, job_id: &str) -> bool {
    text.match_indices(job_id).any(|(at, _)| {
        text[at + job_id.len()..]
            .chars()
            .next()
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '-'))
    })
}

/// Whether a user message opens the job's brief: a line that is "Job ID".
fn opens_brief(text: &str, job_id: &str) -> bool {
    text.lines()
        .any(|line| line.trim() == format!("Job {job_id}"))
}

/// The text of a user message line, from either way Codex logs it.
fn user_text(line: &Value) -> Option<String> {
    let payload = &line["payload"];
    let content = match (line["type"].as_str(), payload["type"].as_str()) {
        (Some("event_msg"), Some("item_completed")) if payload["item"]["type"] == "UserMessage" => {
            &payload["item"]["content"]
        }
        (Some("response_item"), Some("message")) if payload["role"] == "user" => {
            &payload["content"]
        }
        _ => return None,
    };
    Some(
        content
            .as_array()?
            .iter()
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// Whether a line is a tool call, a tool result or an MCP call, whose text may name a job.
fn tool_line(line: &Value) -> bool {
    let kind = line["payload"]["type"].as_str().unwrap_or_default();
    match line["type"].as_str() {
        Some("response_item") => kind.contains("call"),
        Some("event_msg") => {
            kind == "item_completed"
                && line["payload"]["item"]["type"]
                    .as_str()
                    .is_some_and(|t| t.contains("ToolCall"))
        }
        _ => false,
    }
}

fn add(total: &mut Option<Tokens>, model: &str, usage: &Value) {
    let count = |name: &str| usage[name].as_u64().unwrap_or_default();
    let cached = count("cached_input_tokens");
    let tokens = total.get_or_insert_with(|| Tokens {
        model: model.to_string(),
        ..Tokens::default()
    });
    tokens.input += count("input_tokens").saturating_sub(cached);
    tokens.cached_input += cached;
    tokens.output += count("output_tokens");
}

/// What one session log holds for the job.
#[derive(Default)]
struct Found {
    helper: Option<Tokens>,
    helper_turns: BTreeSet<String>,
    ended_turns: BTreeSet<String>,
    window: Option<Tokens>,
}

fn read_session(text: &str, job_id: &str) -> Found {
    let lines: Vec<Value> = text
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let copied_before = lines
        .iter()
        .find(|l| l["type"] == "session_meta")
        .and_then(|l| l["payload"]["subagent_history_start_ordinal"].as_u64())
        .unwrap_or(0);
    let own = lines
        .iter()
        .filter(|l| l["ordinal"].as_u64().is_none_or(|o| o >= copied_before));
    let mut found = Found::default();
    let mut models: BTreeMap<String, String> = BTreeMap::new();
    let mut since_last_response = false;
    for line in own {
        let payload = &line["payload"];
        let turn = payload["turn_id"].as_str().unwrap_or_default().to_string();
        if line["type"] == "turn_context" {
            models.insert(
                turn.clone(),
                payload["model"].as_str().unwrap_or_default().to_string(),
            );
        }
        if user_text(line).is_some_and(|t| opens_brief(&t, job_id)) && !turn.is_empty() {
            found.helper_turns.insert(turn.clone());
        }
        if matches!(
            payload["type"].as_str(),
            Some("task_complete" | "turn_aborted")
        ) {
            found.ended_turns.insert(turn.clone());
        }
        if tool_line(line) && names(&line.to_string(), job_id) {
            since_last_response = true;
        }
        if line["type"] == "token_usage_record" {
            let model = models.get(&turn).cloned().unwrap_or_default();
            if found.helper_turns.contains(&turn) {
                add(&mut found.helper, &model, &payload["usage"]);
            } else if since_last_response {
                add(&mut found.window, &model, &payload["usage"]);
            }
            since_last_response = false;
        }
    }
    found
}

/// Every session log under the folders changed at or after a time.
fn session_logs(folders: &[PathBuf], since_unix: u64) -> Vec<PathBuf> {
    let mut logs = Vec::new();
    let mut stack: Vec<PathBuf> = folders.to_vec();
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let recent = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .is_none_or(|d| d.as_secs() >= since_unix);
            if recent && path.extension().is_some_and(|e| e == "jsonl") {
                logs.push(path);
            }
        }
    }
    logs.sort();
    logs
}

fn sum(into: &mut Option<Tokens>, more: Option<Tokens>) {
    if let Some(more) = more {
        let total = into.get_or_insert_with(|| Tokens {
            model: more.model.clone(),
            ..Tokens::default()
        });
        total.input += more.input;
        total.cached_input += more.cached_input;
        total.output += more.output;
    }
}

/// One job attempt's usage from the Codex logs changed since it was posted, whether accepted, stale or interrupted.
pub fn read_codex(folders: &[PathBuf], job_id: &str, posted_unix: u64) -> JobUsage {
    let (mut helper, mut window) = (None, None);
    let mut helper_seen = false;
    let mut helper_open = false;
    for log in session_logs(folders, posted_unix) {
        let Ok(text) = fs::read_to_string(&log) else {
            continue;
        };
        if !names(&text, job_id) {
            continue;
        }
        let found = read_session(&text, job_id);
        helper_seen |= !found.helper_turns.is_empty();
        helper_open |= found
            .helper_turns
            .iter()
            .any(|t| !found.ended_turns.contains(t));
        sum(&mut helper, found.helper);
        sum(&mut window, found.window);
    }
    let helper = match (helper_seen, helper_open, helper) {
        (false, _, _) => Reading::Unknown,
        (true, true, _) => Reading::Pending,
        (true, false, tokens) => Reading::Known(tokens.unwrap_or_default()),
    };
    let window = window.map_or(Reading::Unknown, Reading::Known);
    JobUsage { helper, window }
}

/// The job's usage from the tool that took it; only Codex's logs are read so far.
pub fn read_usage(tool: &str, job_id: &str, posted_unix: u64) -> JobUsage {
    if tool == "codex" {
        return read_codex(&codex_session_folders(), job_id, posted_unix);
    }
    JobUsage {
        helper: Reading::Unknown,
        window: Reading::Unknown,
    }
}

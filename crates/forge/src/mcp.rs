//! The MCP server over standard input and output: each tool calls one API operation; logs go to standard error.

use std::io::{BufRead, Write};
use std::path::PathBuf;

use serde::Serialize;
use serde_json::{Value, json};

use crate::api::{Api, ApiError};

const PROTOCOL: &str = "2025-06-18";

/// One MCP tool: its name, what it does, its input schema and its hints.
struct Tool {
    name: &'static str,
    description: &'static str,
    input: fn() -> Value,
    read_only: bool,
}

/// The optional course input every tool shares; windows leave it out.
fn course_input() -> Value {
    json!({"type": "string", "description": "The course folder's path. Leave it out to use the learner's course (FORGE_COURSE_DIR); it is never a package id"})
}

fn package_input() -> Value {
    json!({
        "type": "object",
        "properties": {
            "course": course_input(),
            "package": {"type": "string", "description": "The package id, such as W03"},
            "remake": {"type": "boolean", "description": "Make a new version of a delivered package"}
        },
        "required": ["package"],
        "additionalProperties": false
    })
}

fn status_input() -> Value {
    json!({
        "type": "object",
        "properties": {
            "course": course_input(),
            "package": {"type": "string", "description": "The package id, such as W03"}
        },
        "required": ["package"],
        "additionalProperties": false
    })
}

fn next_job_input() -> Value {
    json!({
        "type": "object",
        "properties": {
            "course": course_input(),
            "tool": {"type": "string", "enum": ["claude-code", "codex"], "description": "This window's AI tool"}
        },
        "required": ["tool"],
        "additionalProperties": false
    })
}

fn submit_input() -> Value {
    json!({
        "type": "object",
        "properties": {
            "course": course_input(),
            "job_id": {"type": "string"},
            "reply": {"type": "object", "description": "The helper's reply: a files list plus its role's fields"}
        },
        "required": ["job_id", "reply"],
        "additionalProperties": false
    })
}

const TOOLS: &[Tool] = &[
    Tool {
        name: "start_package",
        description: "Start a package: commits it if ready, otherwise prepares it first. Returns at once.",
        input: package_input,
        read_only: false,
    },
    Tool {
        name: "package_status",
        description: "Read a package's phase, step and delivered page.",
        input: status_input,
        read_only: true,
    },
    Tool {
        name: "next_job",
        description: "Take the next agent job for this window; give its helper_message to a fresh helper.",
        input: next_job_input,
        read_only: false,
    },
    Tool {
        name: "submit_job",
        description: "Hand in a job's reply; its result says the next call.",
        input: submit_input,
        read_only: false,
    },
];

fn tool_list() -> Value {
    let tools: Vec<Value> = TOOLS
        .iter()
        .map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": (t.input)(),
                "annotations": {
                    "readOnlyHint": t.read_only,
                    "idempotentHint": true,
                    "destructiveHint": false,
                    "openWorldHint": false
                }
            })
        })
        .collect();
    json!({ "tools": tools })
}

fn text(args: &Value, name: &str) -> Option<String> {
    args.get(name).and_then(Value::as_str).map(str::to_string)
}

fn result<T: Serialize>(value: Result<T, ApiError>, line: impl Fn(&Value) -> String) -> Value {
    match value {
        Ok(value) => {
            let structured = serde_json::to_value(value).unwrap_or(Value::Null);
            json!({"content": [{"type": "text", "text": line(&structured)}], "structuredContent": structured, "isError": false})
        }
        Err(e) => {
            let structured = json!({"error": e.code(), "message": e.to_string()});
            json!({"content": [{"type": "text", "text": e.to_string()}], "structuredContent": structured, "isError": true})
        }
    }
}

/// Answers one tools/call with the operation it names.
fn call(api: &Api, window: &str, params: &Value) -> Value {
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let course = text(&args, "course").map(PathBuf::from);
    let course = course.as_deref();
    let package = text(&args, "package").unwrap_or_default();
    let message = |v: &Value| v["message"].as_str().unwrap_or_default().to_string();
    match params.get("name").and_then(Value::as_str) {
        Some("start_package") => {
            let remake = args.get("remake").and_then(Value::as_bool).unwrap_or(false);
            result(api.start_package(course, &package, remake), message)
        }
        Some("package_status") => result(api.package_status(course, &package), message),
        Some("next_job") => {
            let tool = text(&args, "tool").unwrap_or_default();
            result(api.next_job(course, window, &tool), |v| {
                match v["kind"].as_str() {
                    Some("job") => format!(
                        "Job {}: {}",
                        v["job_id"].as_str().unwrap_or_default(),
                        crate::api::next_call("job")
                    ),
                    _ => message(v),
                }
            })
        }
        Some("submit_job") => {
            let job_id = text(&args, "job_id").unwrap_or_default();
            let reply = args.get("reply").cloned().unwrap_or(Value::Null);
            result(api.submit_job(course, &job_id, &reply), message)
        }
        other => json!({
            "content": [{"type": "text", "text": format!("No tool {other:?}")}],
            "isError": true
        }),
    }
}

/// Answers one JSON-RPC message; notifications get no answer.
fn answer(api: &Api, window: &str, message: &Value) -> Option<Value> {
    let id = message.get("id")?.clone();
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let reply = match message.get("method").and_then(Value::as_str) {
        Some("initialize") => Ok(json!({
            "protocolVersion": params.get("protocolVersion").and_then(Value::as_str).unwrap_or(PROTOCOL),
            "capabilities": {"tools": {"listChanged": false}},
            "serverInfo": {"name": "forge", "version": env!("CARGO_PKG_VERSION")}
        })),
        Some("ping") => Ok(json!({})),
        Some("tools/list") => Ok(tool_list()),
        Some("tools/call") => Ok(call(api, window, &params)),
        other => Err(json!({"code": -32601, "message": format!("method not found: {other:?}")})),
    };
    Some(match reply {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err(error) => json!({"jsonrpc": "2.0", "id": id, "error": error}),
    })
}

/// Serves MCP on standard input and output until the input ends.
pub fn serve(api: &Api) -> std::io::Result<()> {
    let window = format!("window-{}", std::process::id());
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(message) => answer(api, &window, &message),
            Err(e) => Some(
                json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": e.to_string()}}),
            ),
        };
        if let Some(reply) = reply {
            writeln!(stdout, "{reply}")?;
            stdout.flush()?;
        }
    }
    Ok(())
}

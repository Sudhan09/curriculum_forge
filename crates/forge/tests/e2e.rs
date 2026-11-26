//! The walking skeleton's end-to-end check: one package goes from start_package over MCP to a delivered page.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const REPLY_WAIT: Duration = Duration::from_secs(60);
const DELIVERY_WAIT: Duration = Duration::from_secs(300);

/// The fixtures folder that holds the course-mini course and the canned replies for its jobs.
fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../testkit/fixtures")
}

/// Copies a folder and everything inside it.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("make the target folder");
    for entry in fs::read_dir(from).expect("read the source folder") {
        let entry = entry.expect("read a folder entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("read the entry type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).expect("copy a file");
        }
    }
}

/// A forge MCP server on standard input and output, spoken to as a stand-in window would.
struct Window {
    child: Child,
    input: ChildStdin,
    lines: Receiver<String>,
    next_id: u64,
}

impl Window {
    fn start(course: &Path, desk: &Path, config: &Path) -> Window {
        let mut child = Command::new(env!("CARGO_BIN_EXE_forge"))
            .arg("mcp")
            .env("FORGE_COURSE_DIR", course)
            .env("FORGE_DESK_DIR", desk)
            .env("XDG_CONFIG_HOME", config)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("start forge mcp");
        let input = child.stdin.take().expect("forge mcp takes input");
        let output = child.stdout.take().expect("forge mcp gives output");
        let (send, lines) = channel();
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        let mut window = Window {
            child,
            input,
            lines,
            next_id: 1,
        };
        window.request(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "e2e", "version": "1"}}),
        );
        window.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        window
    }

    fn send(&mut self, message: &Value) {
        writeln!(self.input, "{message}").expect("write to forge mcp");
        self.input.flush().expect("flush to forge mcp");
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            let line = self
                .lines
                .recv_timeout(REPLY_WAIT)
                .expect("forge mcp answers in time");
            let message: Value =
                serde_json::from_str(&line).expect("forge mcp writes only JSON-RPC");
            if message["id"] == json!(id) {
                assert!(message["error"].is_null(), "{method} failed: {message}");
                return message["result"].clone();
            }
        }
    }

    fn call(&mut self, tool: &str, arguments: Value) -> Value {
        let result = self.request("tools/call", json!({"name": tool, "arguments": arguments}));
        assert_ne!(result["isError"], json!(true), "{tool} failed: {result}");
        result["structuredContent"].clone()
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
    }
}

/// Answers one job ticket as a helper would: canned files into the staging folder, then the canned reply.
fn answer(window: &mut Window, ticket: &Value) {
    let role = ticket["role"].as_str().expect("a ticket names its role");
    let canned = fixtures().join("replies").join(role);
    let staging = PathBuf::from(
        ticket["staging_folder"]
            .as_str()
            .expect("a ticket names its staging folder"),
    );
    if canned.join("files").is_dir() {
        copy_tree(&canned.join("files"), &staging);
    }
    let reply: Value = serde_json::from_str(
        &fs::read_to_string(canned.join("reply.json")).expect("a canned reply for the role"),
    )
    .expect("the canned reply is JSON");
    let result = window.call(
        "submit_job",
        json!({"job_id": ticket["job_id"], "reply": reply}),
    );
    assert_eq!(
        result["result"],
        json!("accepted"),
        "the canned {role} reply was not accepted: {result}"
    );
}

#[test]
#[ignore = "container test: runs in check.sh's containers group"]
fn one_package_is_delivered_end_to_end() {
    let root = std::env::temp_dir().join(format!("forge-e2e-{}", std::process::id()));
    let _cleared = fs::remove_dir_all(&root);
    let course = root.join("course");
    copy_tree(&fixtures().join("course-mini"), &course);
    let mut window = Window::start(&course, &root.join("desk"), &root.join("config"));

    window.call("start_package", json!({"package": "P01"}));
    let started = Instant::now();
    loop {
        assert!(
            started.elapsed() < DELIVERY_WAIT,
            "P01 was not delivered within {DELIVERY_WAIT:?}"
        );
        let status = window.call("package_status", json!({"package": "P01"}));
        if status["phase"] == json!("delivered") {
            break;
        }
        let next = window.call("next_job", json!({"tool": "codex"}));
        match next["kind"].as_str() {
            Some("job") => answer(&mut window, &next),
            Some("wait") => thread::sleep(Duration::from_secs(1)),
            Some("done") => break,
            other => panic!("next_job answered {other:?} before P01 was delivered: {next}"),
        }
    }

    let status = window.call("package_status", json!({"package": "P01"}));
    assert_eq!(
        status["phase"],
        json!("delivered"),
        "done came before delivery: {status}"
    );
    let delivered = course.join("packages/P01/delivered/v1");
    for file in ["theory.md", "practical.md", "answers.md", "page.html"] {
        assert!(delivered.join(file).is_file(), "delivered/v1 lacks {file}");
    }
    let _cleaned = fs::remove_dir_all(&root);
}

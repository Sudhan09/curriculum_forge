//! The MCP server over standard input and output: its tools, their hints, and the job tools' answers.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

struct Server {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    next_id: u64,
    course: testkit::TempDir,
    desk: testkit::TempDir,
}

impl Server {
    fn start() -> Server {
        Server::start_with(&[])
    }

    fn start_with(settings: &[(&str, &str)]) -> Server {
        let course = testkit::fixture_course("course-mini").expect("copy the fixture course");
        let desk = testkit::TempDir::new("desk").expect("a desk folder");
        let mut child = Command::new(env!("CARGO_BIN_EXE_forge"))
            .arg("mcp")
            .env("FORGE_COURSE_DIR", course.path())
            .env("FORGE_DESK_DIR", desk.path())
            .env("XDG_CONFIG_HOME", desk.path())
            .envs(settings.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("start forge mcp");
        let input = child.stdin.take().expect("input");
        let output = BufReader::new(child.stdout.take().expect("output"));
        Server {
            child,
            input,
            output,
            next_id: 1,
            course,
            desk,
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        writeln!(
            self.input,
            "{}",
            json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
        )
        .expect("send");
        self.input.flush().expect("flush");
        let mut line = String::new();
        self.output.read_line(&mut line).expect("an answer");
        let message: Value =
            serde_json::from_str(&line).expect("only JSON-RPC reaches standard output");
        assert_eq!(message["id"], json!(id));
        message
    }

    fn call(&mut self, tool: &str, arguments: Value) -> Value {
        self.request("tools/call", json!({"name": tool, "arguments": arguments}))["result"].clone()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
    }
}

#[test]
fn start_status_and_the_job_tools_over_stdio() {
    let mut server = Server::start();
    let init = server.request("initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}));
    assert_eq!(init["result"]["serverInfo"]["name"], "forge");
    writeln!(
        server.input,
        "{}",
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
    )
    .expect("notify");

    let tools = server.request("tools/list", json!({}))["result"]["tools"].clone();
    let names: Vec<&str> = tools
        .as_array()
        .expect("a tool list")
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert_eq!(
        names,
        vec!["start_package", "package_status", "next_job", "submit_job"]
    );
    for tool in tools.as_array().expect("tools") {
        assert_eq!(tool["annotations"]["destructiveHint"], false);
        assert_eq!(
            tool["annotations"]["openWorldHint"], false,
            "the engine reaches no outside service"
        );
    }
    assert_eq!(tools[1]["annotations"]["readOnlyHint"], true);

    let status = server.call("package_status", json!({"package": "P01"}));
    assert_eq!(status["structuredContent"]["phase"], "preparing");

    let next = server.call("next_job", json!({"tool": "codex"}));
    assert_eq!(
        next["structuredContent"]["kind"], "done",
        "nothing was asked for, so no job will come"
    );

    let unknown = server.call(
        "submit_job",
        json!({"job_id": "P01-v1-0001-review-a1", "reply": {"files": []}}),
    );
    assert_eq!(unknown["isError"], true);
    assert_eq!(unknown["structuredContent"]["error"], "unknown_job");

    let missing = server.call("package_status", json!({"package": "P99"}));
    assert_eq!(missing["structuredContent"]["error"], "unknown_package");
}

#[test]
fn an_unknown_method_is_a_json_rpc_error() {
    let mut server = Server::start();
    let reply = server.request("resources/list", json!({}));
    assert_eq!(reply["error"]["code"], -32601);
}

#[test]
fn every_job_tool_reply_names_the_next_call() {
    for result in ["job", "wait", "accepted", "stale"] {
        let text = forge::api::next_call(result);
        assert!(text.contains("next_job"), "{result}: {text}");
    }
    assert!(forge::api::next_call("refused").contains("submit_job"));
    let done = forge::api::next_call("done");
    assert!(
        done.contains("over") && !done.contains("next_job"),
        "{done}"
    );
}

#[test]
fn a_job_carries_the_helpers_whole_message() {
    use agents::{FileDesk, JobDesk, JobTicket};
    let mut server = Server::start();
    let staging = server.desk.path().join("P01-v1-0002-write-code-a1");
    std::fs::create_dir_all(&staging).expect("a staging folder");
    for name in ["brief.md", "manifest.json"] {
        std::fs::write(staging.join(name), "{}").expect("a staged file");
    }
    let ticket = JobTicket {
        job_id: "P01-v1-0002-write-code-a1".to_string(),
        package: "P01".to_string(),
        role: "write-code".to_string(),
        staging_folder: staging.clone(),
        brief_path: staging.join("brief.md"),
        reply_schema_path: None,
        continue_helper: None,
        posted_unix: 1_000,
    };
    FileDesk::new(server.course.path())
        .post(&ticket)
        .expect("the job is posted");
    let job = server.call("next_job", json!({"tool": "codex"}))["structuredContent"].clone();
    assert_eq!(job["kind"], "job");
    let message = job["helper_message"].as_str().unwrap_or_default();
    assert_eq!(message, ticket.helper_message());
    assert!(
        message.lines().next() == Some("Job P01-v1-0002-write-code-a1"),
        "{message}"
    );
    for part in [
        staging.join("brief.md").to_string_lossy().to_string(),
        staging.to_string_lossy().to_string(),
        "out/".to_string(),
        "JSON".to_string(),
    ] {
        assert!(message.contains(&part), "{part} is missing from: {message}");
    }
}

#[test]
fn every_tools_course_input_says_what_it_is() {
    let mut server = Server::start();
    let tools = server.request("tools/list", json!({}))["result"]["tools"].clone();
    for tool in tools.as_array().expect("tools") {
        let course = tool["inputSchema"]["properties"]["course"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            course.contains("course folder") && course.contains("Leave it out"),
            "{}: {course}",
            tool["name"]
        );
    }
}

/// Posts one job of the given role and takes it with next_job.
fn take_one(server: &mut Server, role: &str) -> Value {
    use agents::{FileDesk, JobDesk, JobTicket};
    let job_id = format!("P01-v1-0002-{role}-a1");
    let staging = server.desk.path().join(&job_id);
    std::fs::create_dir_all(&staging).expect("a staging folder");
    for name in ["brief.md", "manifest.json"] {
        std::fs::write(staging.join(name), "{}").expect("a staged file");
    }
    let ticket = JobTicket {
        job_id,
        package: "P01".to_string(),
        role: role.to_string(),
        staging_folder: staging.clone(),
        brief_path: staging.join("brief.md"),
        reply_schema_path: None,
        continue_helper: None,
        posted_unix: 1_000,
    };
    FileDesk::new(server.course.path())
        .post(&ticket)
        .expect("the job is posted");
    server.call("next_job", json!({"tool": "codex"}))["structuredContent"].clone()
}

#[test]
fn a_judging_job_names_the_judge_helper() {
    for role in ["review", "close", "second-review"] {
        let mut server = Server::start_with(&[("FORGE_JUDGE_AGENT", "forge_judge")]);
        assert_eq!(
            take_one(&mut server, role)["helper_type"],
            "forge_judge",
            "{role}"
        );
    }
    let mut server = Server::start_with(&[("FORGE_JUDGE_AGENT", "forge_judge")]);
    assert_eq!(take_one(&mut server, "write-code").get("helper_type"), None);
    let mut server = Server::start();
    assert_eq!(take_one(&mut server, "review").get("helper_type"), None);
}

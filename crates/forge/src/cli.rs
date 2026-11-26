//! The command line: each command calls one API operation and prints its JSON reply.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use serde::Serialize;

use crate::api::{Api, ApiError};
use crate::log::{JsonLines, Sink};
use crate::settings::Settings;

const USAGE: &str = "usage: forge start-package ID [--remake] [--course DIR] | forge package-status ID [--course DIR] | forge stop-check [--course DIR] | forge mcp";

/// A command's words after its name: the package id and the flags.
struct Words {
    package: Option<String>,
    course: Option<PathBuf>,
    remake: bool,
}

fn words(args: &[String]) -> Result<Words, String> {
    let mut found = Words {
        package: None,
        course: None,
        remake: false,
    };
    let mut rest = args.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--remake" => found.remake = true,
            "--course" => {
                found.course = Some(PathBuf::from(rest.next().ok_or("--course needs a folder")?))
            }
            "--package" => {
                found.package = Some(rest.next().ok_or("--package needs an id")?.clone())
            }
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other => found.package = Some(other.to_string()),
        }
    }
    Ok(found)
}

fn print<T: Serialize>(value: &T) -> ExitCode {
    let text = serde_json::to_string_pretty(value).unwrap_or_default();
    match writeln!(std::io::stdout(), "{text}") {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn fail(message: &str, code: u8) -> ExitCode {
    let _written = writeln!(std::io::stderr(), "forge: {message}");
    ExitCode::from(code)
}

fn api_failure(e: &ApiError) -> ExitCode {
    fail(&format!("{} ({})", e, e.code()), 1)
}

/// Serves MCP with its log lines on standard error, since standard output carries MCP messages.
fn serve_logged(api: &Api) -> std::io::Result<()> {
    let sink = Sink::Stream(std::sync::Mutex::new(Box::new(std::io::stderr())));
    let level = api.settings().log_level.clone();
    let _set = tracing::subscriber::set_global_default(JsonLines::new(sink, &level));
    crate::mcp::serve(api)
}

/// The Stop hook's command: it answers only to keep a window going, and always exits 0, so it never traps one.
fn stop_check(args: &[String]) -> ExitCode {
    let hook_input = std::io::read_to_string(std::io::stdin()).unwrap_or_default();
    let window = serde_json::from_str::<serde_json::Value>(&hook_input)
        .ok()
        .and_then(|v| v["session_id"].as_str().map(str::to_string))
        .unwrap_or_default();
    let reason = Settings::load()
        .ok()
        .zip(words(args).ok())
        .and_then(|(settings, found)| {
            Api::new(settings)
                .stop_check(found.course.as_deref(), &window)
                .ok()
                .flatten()
        });
    if let Some(reason) = reason {
        let _shown = print(&serde_json::json!({"decision": "block", "reason": reason}));
    }
    ExitCode::SUCCESS
}

/// Runs one command from the program's arguments.
pub fn main(args: &[String]) -> ExitCode {
    crate::log::quiet_panics();
    if args.first().map(String::as_str) == Some("stop-check") {
        return stop_check(args.get(1..).unwrap_or_default());
    }
    let settings = match Settings::load() {
        Ok(settings) => settings,
        Err(e) => return fail(&e.to_string(), 2),
    };
    let api = Api::new(settings);
    let Some(command) = args.first() else {
        return fail(USAGE, 2);
    };
    let found = match words(args.get(1..).unwrap_or_default()) {
        Ok(found) => found,
        Err(e) => return fail(&format!("{e}\n{USAGE}"), 2),
    };
    let course = found.course.as_deref();
    match (command.as_str(), found.package.as_deref()) {
        ("start-package", Some(id)) => api
            .start_package(course, id, found.remake)
            .map_or_else(|e| api_failure(&e), |s| print(&s)),
        ("package-status", Some(id)) => api
            .package_status(course, id)
            .map_or_else(|e| api_failure(&e), |s| print(&s)),
        ("job", Some(id)) => {
            if let Ok(dir) = api.settings().course_dir(course) {
                let sink = Sink::Packages(dir, std::sync::Mutex::new(Box::new(std::io::stderr())));
                let level = api.settings().log_level.clone();
                let _set = tracing::subscriber::set_global_default(JsonLines::new(sink, &level));
            }
            match api.run_job(course, id) {
                Ok(_) => ExitCode::SUCCESS,
                Err(e) => api_failure(&e),
            }
        }
        ("mcp", None) => match serve_logged(&api) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => fail(&e.to_string(), 1),
        },
        _ => fail(USAGE, 2),
    }
}

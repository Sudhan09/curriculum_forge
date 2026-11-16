//! The command line: each command calls one API operation and prints its JSON reply.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use serde::Serialize;

use crate::api::{Api, ApiError};
use crate::settings::Settings;

const USAGE: &str = "usage: forge start-package ID [--remake] [--course DIR] | forge package-status ID [--course DIR] | forge mcp";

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

/// Runs one command from the program's arguments.
pub fn main(args: &[String]) -> ExitCode {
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
        ("job", Some(id)) => match api.run_job(course, id) {
            Ok(_) => ExitCode::SUCCESS,
            Err(e) => api_failure(&e),
        },
        ("mcp", None) => match crate::mcp::serve(&api) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => fail(&e.to_string(), 1),
        },
        _ => fail(USAGE, 2),
    }
}

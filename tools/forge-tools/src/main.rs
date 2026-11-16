//! Hand-run tools: imports and calibration.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: forge-tools import --weekly DIR --out COURSE [--proof]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut weekly = None;
    let mut out = None;
    let mut proof = false;
    let mut rest = args.iter().skip(1);
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--weekly" => weekly = rest.next().map(PathBuf::from),
            "--out" => out = rest.next().map(PathBuf::from),
            "--proof" => proof = true,
            _ => weekly = None,
        }
    }
    let (Some("import"), Some(weekly), Some(out)) = (args.first().map(String::as_str), weekly, out)
    else {
        let _written = writeln!(std::io::stderr(), "{USAGE}");
        return ExitCode::from(2);
    };
    match forge_tools::import::import(&weekly, &out, proof) {
        Ok(changed) => {
            let said = if changed { "imported" } else { "unchanged" };
            let _written = writeln!(std::io::stdout(), "{said}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            let _written = writeln!(std::io::stderr(), "forge-tools: {e}");
            ExitCode::FAILURE
        }
    }
}

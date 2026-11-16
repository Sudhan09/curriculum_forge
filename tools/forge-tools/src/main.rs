//! Hand-run tools: imports and calibration.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: forge-tools import --weekly DIR --study-master DIR --out COURSE [--proof] | forge-tools import-prior --weekly DIR --packages DIR --out COURSE";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut weekly = None;
    let mut packages = None;
    let mut study_master = None;
    let mut out = None;
    let mut proof = false;
    let mut rest = args.iter().skip(1);
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--weekly" => weekly = rest.next().map(PathBuf::from),
            "--out" => out = rest.next().map(PathBuf::from),
            "--packages" => packages = rest.next().map(PathBuf::from),
            "--study-master" => study_master = rest.next().map(PathBuf::from),
            "--proof" => proof = true,
            _ => weekly = None,
        }
    }
    let result = match (args.first().map(String::as_str), weekly, packages, out) {
        (Some("import"), Some(weekly), None, Some(out)) if study_master.is_some() => {
            let study_master = study_master.unwrap_or_default();
            forge_tools::import::import(&weekly, &study_master, &out, proof)
                .map(|changed| if changed { "imported" } else { "unchanged" }.to_string())
        }
        (Some("import-prior"), Some(weekly), Some(packages), Some(out)) => {
            forge_tools::prior::import_prior(&packages, &weekly.join("references"), &out)
                .map(|weeks| format!("imported prior work for {weeks} weeks"))
        }
        _ => {
            let _written = writeln!(std::io::stderr(), "{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(said) => {
            let _written = writeln!(std::io::stdout(), "{said}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            let _written = writeln!(std::io::stderr(), "forge-tools: {e}");
            ExitCode::FAILURE
        }
    }
}

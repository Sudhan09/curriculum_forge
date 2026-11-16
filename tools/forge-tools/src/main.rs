//! Hand-run tools: imports and calibration.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: forge-tools import --weekly DIR --study-master DIR --out COURSE [--proof] | forge-tools import-prior --weekly DIR --packages DIR --out COURSE | forge-tools calibrate prepare --private DIR --course DIR | forge-tools calibrate score --private DIR --course DIR --modes FILE --date YYYY-MM-DD";

/// Runs calibrate prepare or score with its flags, and says what it did.
fn calibrate(args: &[String]) -> Option<Result<String, Box<dyn std::error::Error>>> {
    let flag = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|at| args.get(at + 1))
            .map(PathBuf::from)
    };
    let (private, course) = (flag("--private")?, flag("--course")?);
    let course = match course::Course::open(&course) {
        Ok(course) => course,
        Err(e) => return Some(Err(e.into())),
    };
    Some(match args.get(1).map(String::as_str) {
        Some("prepare") => forge_tools::calibrate::prepare(&private, &course)
            .map(|jobs| format!("wrote {jobs} judge jobs"))
            .map_err(Into::into),
        Some("score") => {
            let modes = flag("--modes")?;
            let date = flag("--date")?;
            forge_tools::calibrate::score(&private, &course, &modes, &date.to_string_lossy())
                .map(|records| {
                    let judging = records
                        .iter()
                        .filter(|r| r.mode == checks::Mode::Judging)
                        .count();
                    format!("scored {} checks; {judging} judge", records.len())
                })
                .map_err(Into::into)
        }
        _ => return None,
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("calibrate") {
        return match calibrate(&args) {
            Some(Ok(said)) => {
                let _written = writeln!(std::io::stdout(), "{said}");
                ExitCode::SUCCESS
            }
            Some(Err(e)) => {
                let _written = writeln!(std::io::stderr(), "forge-tools: {e}");
                ExitCode::FAILURE
            }
            None => {
                let _written = writeln!(std::io::stderr(), "{USAGE}");
                ExitCode::from(2)
            }
        };
    }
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

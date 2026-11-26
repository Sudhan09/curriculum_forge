//! Hand-run tools: imports and calibration.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: forge-tools import --weekly DIR --study-master DIR --out COURSE [--proof] | forge-tools import-prior --weekly DIR --packages DIR --out COURSE | forge-tools calibrate prepare --private DIR --course DIR | forge-tools calibrate score --private DIR --course DIR --modes FILE --date YYYY-MM-DD | forge-tools proof-report [--course DIR] WEEK... | forge-tools lab-image --course DIR --through WEEK";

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

/// Prints each named week's proof report, and fails unless every week passes.
fn proof_report(args: &[String]) -> ExitCode {
    let mut named = None;
    let mut weeks = Vec::new();
    let mut rest = args.iter().skip(1);
    while let Some(word) = rest.next() {
        if word == "--course" {
            named = rest.next().map(PathBuf::from);
        } else {
            weeks.push(word.as_str());
        }
    }
    let Some(dir) = forge_tools::proof::course_dir(named.as_deref()).filter(|_| !weeks.is_empty())
    else {
        let _written = writeln!(std::io::stderr(), "{USAGE}");
        return ExitCode::from(2);
    };
    let course = match course::Course::open(&dir) {
        Ok(course) => course,
        Err(e) => {
            let _written = writeln!(std::io::stderr(), "forge-tools: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut said = String::new();
    let mut passed = true;
    for week in weeks {
        match course::PackageId::parse(&course, week) {
            Ok(id) => {
                let report = forge_tools::proof::report(&course, &id);
                passed &= report.failures().is_empty();
                said.push_str(&report.to_string());
            }
            Err(e) => {
                let _written = writeln!(std::io::stderr(), "forge-tools: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    let _written = write!(std::io::stdout(), "{said}");
    if passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Builds the course's lab image for the weeks up to the one named, and pins it in the course's lab setup.
fn lab_image(args: &[String]) -> ExitCode {
    let flag = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|at| args.get(at + 1))
    };
    let (Some(dir), Some(through)) = (flag("--course"), flag("--through")) else {
        let _written = writeln!(std::io::stderr(), "{USAGE}");
        return ExitCode::from(2);
    };
    let tool = std::env::var("FORGE_CONTAINER_TOOL").unwrap_or_else(|_| "podman".to_string());
    let built = course::Course::open(std::path::Path::new(dir))
        .map_err(|e| e.to_string())
        .and_then(|course| {
            let week = course::PackageId::parse(&course, through).map_err(|e| e.to_string())?;
            forge_tools::lab::build(&course, &week, &tool).map_err(|e| e.to_string())
        });
    match built {
        Ok(image) => {
            let _written = writeln!(std::io::stdout(), "the lab's python image is {image}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            let _written = writeln!(std::io::stderr(), "forge-tools: {e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("proof-report") {
        return proof_report(&args);
    }
    if args.first().map(String::as_str) == Some("lab-image") {
        return lab_image(&args);
    }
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

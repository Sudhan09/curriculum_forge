//! Every check, for each rule the 30 accepted weeks followed, passes them all; skipped without FORGE_PRIVATE_DIR.
#![allow(
    clippy::expect_used,
    clippy::print_stderr,
    reason = "a test that may skip"
)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use checks::{CheckInputs, run_all};
use course::{Course, PackageId};
use serde_json::{Value, json};

/// Each accepted week: its id, calendar week and kind, from the repo engine's weeks.yaml.
const WEEKS: [(&str, u32, &str); 30] = [
    ("W01", 1, "normal"),
    ("W02", 2, "normal"),
    ("W03", 3, "normal"),
    ("W04", 4, "normal"),
    ("W05", 5, "normal"),
    ("W06", 6, "normal"),
    ("W07", 7, "normal"),
    ("W08", 8, "normal"),
    ("W09", 9, "normal"),
    ("W10", 10, "normal"),
    ("W11", 11, "normal"),
    ("W12", 12, "normal"),
    ("W13", 13, "normal"),
    ("W14", 14, "normal"),
    ("W15", 15, "normal"),
    ("W16", 16, "capstone"),
    ("W17", 17, "capstone"),
    ("PF-1", 18, "program"),
    ("PF-2", 19, "program"),
    ("PF-3", 20, "program"),
    ("W18", 21, "normal"),
    ("W19", 22, "normal"),
    ("W20", 23, "normal"),
    ("W21", 24, "normal"),
    ("W22", 25, "normal"),
    ("W23", 26, "normal"),
    ("W24", 27, "normal"),
    ("W25", 28, "normal"),
    ("W26", 29, "capstone"),
    ("W27", 30, "normal"),
];

/// The weeks written on the approved templates, each with five topic days.
const APPROVED: [&str; 2] = ["W05", "W06"];

/// Which accepted weeks must pass a rule.
enum Weeks {
    All,
    AllBut(&'static [&'static str]),
    Only(&'static [&'static str]),
}

impl Weeks {
    fn holds_for(&self, week: &str) -> bool {
        match self {
            Weeks::All => true,
            Weeks::AllBut(not) => !not.contains(&week),
            Weeks::Only(only) => only.contains(&week),
        }
    }
}

/// A rule the accepted weeks followed: its check, words its problems hold ("" for any) and the weeks that must pass it.
/// A problem belongs to the first rule of its check that it matches.
const RULES: &[(&str, &str, Weeks)] = &[
    ("answers", "", Weeks::All),
    ("leaks", "", Weeks::All),
    ("banned", "time estimate", Weeks::All),
    ("banned", "meta line", Weeks::All),
    ("banned", "internal code", Weeks::All),
    ("banned", "dialogue characters", Weeks::All),
    (
        "banned",
        "an em dash",
        Weeks::AllBut(&["W04", "W08", "W09", "W10", "W12", "W13", "W14", "W22"]),
    ),
    ("banned", "title-case heading", Weeks::AllBut(&["W07"])),
    (
        "links",
        "",
        Weeks::AllBut(&[
            "W07", "W08", "W09", "W10", "W11", "W12", "W18", "W19", "W20",
        ]),
    ),
    (
        "shape",
        "no '## Put it together' heading",
        Weeks::AllBut(&APPROVED),
    ),
    ("shape", "no '", Weeks::All),
    ("shape", "comes before", Weeks::All),
    ("shape", "", Weeks::Only(&APPROVED)),
    ("flow", "", Weeks::Only(&APPROVED)),
];

/// The drafts a week of this kind must have to count: a capstone week's only draft here is its Answers.
fn expected(kind: &str) -> &'static [&'static str] {
    if kind == "capstone" {
        &["answers"]
    } else {
        &["theory", "practical", "answers"]
    }
}

/// Whether a week was read whole: every draft its kind has.
fn complete(kind: &str, files: &BTreeMap<String, Vec<u8>>) -> bool {
    expected(kind)
        .iter()
        .all(|k| files.contains_key(&format!("drafts/{k}.md")))
}

#[test]
fn a_week_counts_only_with_every_document_its_kind_has() {
    let drafts = |kinds: &[&str]| -> BTreeMap<String, Vec<u8>> {
        kinds
            .iter()
            .map(|k| (format!("drafts/{k}.md"), Vec::new()))
            .collect()
    };
    assert!(!complete("normal", &drafts(&["theory", "answers"])));
    assert!(complete(
        "normal",
        &drafts(&["theory", "practical", "answers"])
    ));
    assert!(!complete("program", &drafts(&["practical"])));
    assert!(complete("capstone", &drafts(&["answers"])));
}

/// A week's link name stem: W05 is week05, PF-1 is pf-1.
fn stem(id: &str) -> String {
    let id = id.to_lowercase();
    match id.strip_prefix('w') {
        Some(digits) => format!("week{digits}"),
        None => id,
    }
}

/// The fixture course with the 30 accepted weeks' plans, and their documents as prior work.
fn course(accepted: &Path) -> testkit::TempDir {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let curriculum = dir.path().join("design/curriculum");
    let plan: Value =
        serde_json::from_str(&fs::read_to_string(curriculum.join("P01.json")).expect("P01"))
            .expect("JSON");
    let mut packages = Vec::new();
    for (id, calendar, kind) in WEEKS {
        let mut week = plan.clone();
        week["id"] = id.into();
        week["calendar"] = calendar.into();
        week["kind"] = kind.into();
        if APPROVED.contains(&id) {
            let day = plan["days"][0].clone();
            let days: Vec<Value> = ["Mon", "Tue", "Wed", "Thu", "Fri"]
                .iter()
                .enumerate()
                .map(|(n, weekday)| {
                    let mut d = day.clone();
                    d["day"] = (n + 1).to_string().into();
                    d["weekday"] = (*weekday).into();
                    d["shape"] = "content".into();
                    d
                })
                .collect();
            week["days"] = days.into();
        }
        fs::write(curriculum.join(format!("{id}.json")), week.to_string()).expect("a plan");
        packages.push(json!({"id": id, "title": id}));
        let prior = dir.path().join("design/prior").join(id);
        for kind in ["theory", "practical", "answers", "capstone"] {
            let file = accepted
                .join(id.to_lowercase())
                .join(format!("{}_{kind}.md", stem(id)));
            if file.exists() {
                fs::create_dir_all(&prior).expect("the prior folder");
                fs::copy(&file, prior.join(format!("{kind}.md"))).expect("a prior document");
            }
        }
    }
    fs::remove_file(curriculum.join("P01.json")).expect("drop P01");
    fs::write(
        curriculum.join("curriculum.json"),
        json!({"schema": 1, "packages": packages}).to_string(),
    )
    .expect("the curriculum");
    fs::write(
        dir.path().join("design/visualizations/map.json"),
        json!({"schema": 1, "topics": []}).to_string(),
    )
    .expect("the picture map");
    dir
}

#[test]
fn every_followed_rule_passes_the_accepted_weeks() {
    let Some(private) = std::env::var_os("FORGE_PRIVATE_DIR").filter(|p| !p.is_empty()) else {
        assert!(
            std::env::var("FORGE_REQUIRE_PRIVATE").as_deref() != Ok("1"),
            "FORGE_REQUIRE_PRIVATE is set but FORGE_PRIVATE_DIR is not"
        );
        eprintln!("skipped: FORGE_PRIVATE_DIR is not set, so the accepted weeks can't be read");
        return;
    };
    let accepted = Path::new(&private).join("accepted");
    let dir = course(&accepted);
    let course = Course::open(dir.path()).expect("the accepted weeks' course loads");
    let mut read = 0;
    let mut broken = Vec::new();
    let required = std::env::var("FORGE_REQUIRE_PRIVATE").as_deref() == Ok("1");
    for (id, _, kind) in WEEKS {
        let mut files = BTreeMap::new();
        for kind in ["theory", "practical", "answers"] {
            let file = accepted
                .join(id.to_lowercase())
                .join(format!("{}_{kind}.md", stem(id)));
            if let Ok(bytes) = fs::read(&file) {
                files.insert(format!("drafts/{kind}.md"), bytes);
            }
        }
        if !complete(kind, &files) {
            assert!(!required, "{id} lacks a document its kind has");
            continue;
        }
        read += 1;
        let package = PackageId::parse(&course, id).expect("a curriculum id");
        for report in run_all(&CheckInputs::for_package(&course, &package, files)) {
            for finding in &report.findings {
                let problems = finding
                    .what
                    .split_once(": ")
                    .map_or(finding.what.as_str(), |(_, rest)| rest);
                for problem in problems.split("; ") {
                    let rule = RULES.iter().find(|(check, words, _)| {
                        *check == report.check && problem.contains(words)
                    });
                    if rule.is_some_and(|(_, _, weeks)| weeks.holds_for(id)) {
                        broken.push(format!(
                            "{id} {} ({}, {}): {problem}",
                            report.check, finding.document, finding.section
                        ));
                    }
                }
            }
        }
    }
    if required {
        assert_eq!(read, WEEKS.len(), "not every accepted week was read");
    }
    assert!(
        broken.is_empty(),
        "false alarms on accepted weeks:\n{}",
        broken.join("\n")
    );
}

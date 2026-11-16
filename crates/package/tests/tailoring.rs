//! Tailoring after commit: at most three attempts before the deadline; the newest certified version is delivered.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

mod common;

use std::collections::BTreeMap;
use std::fs;

use common::committed;
use package::{
    Action, ChangeReview, Package, Phase, RESERVE_BYTES, StepOutcome, TailoredVersion, Tailoring,
};
use serde_json::json;

const BEFORE_DEADLINE: u64 = 2_000;
const DEADLINE: u64 = 4_600;

/// A judging report from every stored check, over this candidate: the newest drafts with the change, and the code.
fn reports(
    package: &Package,
    changes: &BTreeMap<String, Vec<u8>>,
    passed: bool,
) -> BTreeMap<String, Vec<u8>> {
    let checks: Vec<String> = package
        .state()
        .index
        .keys()
        .filter_map(|p| {
            Some(
                p.strip_prefix("checks/")?
                    .strip_suffix(".json")?
                    .to_string(),
            )
        })
        .collect();
    assert!(!checks.is_empty(), "the fixture has stored checks");
    checks
        .into_iter()
        .map(|name| {
            let stored: serde_json::Value = serde_json::from_slice(
                &package
                    .read(&format!("checks/{name}.json"))
                    .expect("a stored report"),
            )
            .expect("JSON");
            let mut report: serde_json::Value =
                serde_json::from_slice(&report(package, changes, passed)).expect("JSON");
            report["implementation_hash"] = stored["implementation_hash"].clone();
            report["rule_data_hash"] = stored["rule_data_hash"].clone();
            (name, report.to_string().into_bytes())
        })
        .collect()
}

/// A judging report over this candidate: the newest drafts with the change, and the code.
fn report(package: &Package, changes: &BTreeMap<String, Vec<u8>>, passed: bool) -> Vec<u8> {
    let mut judged = serde_json::Map::new();
    for (path, hash) in &package.state().index {
        if path.starts_with("code/") || path.starts_with("drafts/") {
            judged.insert(path.clone(), json!(hash));
        }
    }
    for (path, bytes) in changes {
        judged.insert(path.clone(), json!(files::FileHash::of(bytes).to_string()));
    }
    json!({"mode": "judging", "passed": passed, "judged": judged, "findings": []})
        .to_string()
        .into_bytes()
}

fn change(package: &Package, theory: &str, passed: bool, room: bool) -> Tailoring {
    let files = BTreeMap::from([("drafts/theory.md".to_string(), theory.as_bytes().to_vec())]);
    let reports = reports(package, &files, passed);
    let (_dir, course, _id) = common::open();
    let documents = package::DOCUMENTS
        .iter()
        .map(|kind| ((*kind).to_string(), format!("# {kind}\n")))
        .collect();
    Tailoring::Changed(TailoredVersion {
        files,
        reports,
        page: page::build(&course, &documents).expect("the page verifies"),
        room,
        review: Some(ChangeReview {
            author_job: "P01-v1-0030-tailor-a1".to_string(),
            reviewer_job: "P01-v1-0031-review-a1".to_string(),
            approved: true,
            evidence: "the change fits the profile".to_string(),
        }),
    })
}

fn attempt(package: &mut Package, number: u32, tailoring: Tailoring) {
    assert_eq!(package.next_action(), Action::StartTailoring(number));
    package.apply(StepOutcome::TailoringStarted).expect("start");
    assert_eq!(package.next_action(), Action::Tailor(number));
    package
        .apply(StepOutcome::Tailored(tailoring))
        .expect("tailor");
}

fn deliver(package: &mut Package) {
    assert_eq!(package.next_action(), Action::Deliver);
    package.apply(StepOutcome::Delivered).expect("deliver");
    assert_eq!(package.status().phase, Phase::Delivered);
}

fn delivered(package: &Package, kind: &str) -> String {
    String::from_utf8(
        package
            .read(&format!("delivered/v1/{kind}.md"))
            .expect(kind),
    )
    .expect("UTF-8")
}

#[test]
fn three_failed_tailoring_attempts_deliver_the_certified_version() {
    let (_dir, _course, _id, mut package) = committed();
    package.use_time(BEFORE_DEADLINE);
    for number in 1..=3 {
        let failing = change(&package, "# theory\ntailored\n", false, true);
        attempt(&mut package, number, failing);
    }
    deliver(&mut package);
    assert_eq!(delivered(&package, "theory"), "# theory\n");
}

#[test]
fn a_passing_change_is_delivered_and_keeps_every_other_certified_part() {
    let (_dir, _course, _id, mut package) = committed();
    package.use_time(BEFORE_DEADLINE);
    let passing = change(&package, "# theory\ntailored\n", true, true);
    attempt(&mut package, 1, passing);
    let failing = change(&package, "# theory\nworse\n", false, true);
    attempt(&mut package, 2, failing);
    package
        .apply(StepOutcome::TailoringStarted)
        .expect("start 3");
    package
        .apply(StepOutcome::Tailored(Tailoring::NoChange))
        .expect("no change");
    deliver(&mut package);
    assert_eq!(delivered(&package, "theory"), "# theory\ntailored\n");
    assert_eq!(delivered(&package, "practical"), "# practical\n");
}

#[test]
fn a_tailored_version_is_checked_as_a_whole_package() {
    let (_dir, _course, _id, mut package) = committed();
    package.use_time(BEFORE_DEADLINE);
    let files = BTreeMap::from([("drafts/theory.md".to_string(), b"# theory\nonly\n".to_vec())]);
    let partial = json!({"mode": "judging", "passed": true, "judged": {"drafts/theory.md": "x"}, "findings": []});
    let Tailoring::Changed(mut version) = change(&package, "# theory\nonly\n", true, true) else {
        panic!("a change");
    };
    version.files = files;
    version.reports = BTreeMap::from([("lines".to_string(), partial.to_string().into_bytes())]);
    attempt(&mut package, 1, Tailoring::Changed(version));
    assert_eq!(
        package.tailoring().attempts[0].result.as_deref(),
        Some("dropped")
    );
    assert_eq!(package.tailoring().newest, None);
}

#[test]
fn tailoring_never_uses_the_delivery_reserve() {
    let (_dir, _course, _id, mut package) = committed();
    package.use_time(BEFORE_DEADLINE);
    let no_room = change(&package, "# theory\ntailored\n", true, false);
    attempt(&mut package, 1, no_room);
    assert_eq!(
        package.tailoring().newest,
        None,
        "no room above the reserve drops it"
    );
    let reserve = fs::metadata(package.dir().join("reserve.bin")).expect("the reserve");
    assert_eq!(reserve.len(), RESERVE_BYTES);
    package.use_time(DEADLINE);
    deliver(&mut package);
    assert_eq!(delivered(&package, "theory"), "# theory\n");
}

#[test]
fn a_dead_tailoring_attempt_counts_as_used() {
    let (_dir, course, id, mut package) = committed();
    package.use_time(BEFORE_DEADLINE);
    package
        .apply(StepOutcome::TailoringStarted)
        .expect("start 1");
    drop(package);
    let mut package = Package::open(&course, &id).expect("restart");
    package.use_time(BEFORE_DEADLINE);
    assert_eq!(
        package.next_action(),
        Action::Tailor(1),
        "no fresh attempt after a crash"
    );
    package
        .apply(StepOutcome::Tailored(Tailoring::Dead))
        .expect("dead");
    attempt(&mut package, 2, Tailoring::Dead);
    attempt(&mut package, 3, Tailoring::Dead);
    deliver(&mut package);
}

#[test]
fn no_window_in_tailoring_delivers_at_the_deadline() {
    let (_dir, _course, _id, mut package) = committed();
    package.use_time(BEFORE_DEADLINE);
    package
        .apply(StepOutcome::TailoringStarted)
        .expect("start 1");
    package.use_time(DEADLINE);
    deliver(&mut package);
    assert_eq!(delivered(&package, "theory"), "# theory\n");
}

#[test]
fn delivery_never_posts_a_job() {
    let (_dir, _course, _id, mut package) = committed();
    assert_eq!(
        package.next_action(),
        Action::Deliver,
        "with no time told, nothing waits on an agent"
    );
    deliver(&mut package);
}

#[test]
fn a_change_its_author_reviewed_or_missing_a_check_is_dropped() {
    let (_dir, _course, _id, mut package) = committed();
    package.use_time(BEFORE_DEADLINE);
    let mut own = change(&package, "# theory\nself-judged\n", true, true);
    if let Tailoring::Changed(version) = &mut own
        && let Some(review) = &mut version.review
    {
        review.reviewer_job = review.author_job.clone();
    }
    attempt(&mut package, 1, own);
    let mut partial = change(&package, "# theory\nhalf-checked\n", true, true);
    if let Tailoring::Changed(version) = &mut partial {
        version.reports.clear();
    }
    attempt(&mut package, 2, partial);
    let results: Vec<_> = package
        .tailoring()
        .attempts
        .iter()
        .map(|a| a.result.clone())
        .collect();
    assert_eq!(
        results,
        vec![Some("dropped".to_string()), Some("dropped".to_string())]
    );
}

#[test]
fn a_tailoring_step_that_cannot_finish_puts_back_the_files_it_replaced() {
    let (_dir, course, id, mut package) = committed();
    package.use_time(BEFORE_DEADLINE);
    assert_eq!(package.next_action(), Action::StartTailoring(1));
    package.apply(StepOutcome::TailoringStarted).expect("start");
    fs::create_dir_all(package.dir().join("tailoring/a1/review.json")).expect("block review.json");
    let passing = change(&package, "# theory\ntailored\n", true, true);
    assert!(
        package.apply(StepOutcome::Tailored(passing)).is_err(),
        "the rename onto a folder fails after tailoring.json was replaced"
    );
    drop(package);
    let mut reopened = Package::open(&course, &id).expect("the reopen drops the stuck journal");
    let index: Vec<String> = reopened.state().index.keys().cloned().collect();
    for path in index {
        assert!(reopened.read(&path).is_some(), "{path} matches its hash");
    }
    reopened
        .deliver_now()
        .expect("deliver the certified version");
    assert_eq!(delivered(&reopened, "theory"), "# theory\n");
}

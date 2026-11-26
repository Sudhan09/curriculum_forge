//! The repair loop with scripted fakes: findings block delivery until the checks or the Reviewer close them.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::time::Duration;

use agents::{AgentSettings, Agents};
use course::{Course, PackageId};
use engine::{Context, OnFirstUse, Outcome, run_package};
use package::{ConditionStatus, Package};
use runs::Runs;
use serde_json::{Value, json};
use testkit::{FakeClock, FakeDesk, FakeLab, TempDir};

struct Fixture {
    _dir: TempDir,
    desk_dir: TempDir,
    course: Course,
    id: PackageId,
    desk: FakeDesk,
}

fn fixture() -> Fixture {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let desk_dir = TempDir::new("desk").expect("a desk folder");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    Package::open(&course, &id)
        .expect("open P01")
        .request()
        .expect("the learner asks");
    Fixture {
        _dir: dir,
        desk_dir,
        course,
        id,
        desk: FakeDesk::default(),
    }
}

fn run(f: &Fixture) -> Outcome {
    let desk = f.desk.clone();
    let desk_dir = f.desk_dir.path().to_path_buf();
    let agents = OnFirstUse::new(move || {
        Ok(Agents::new(
            desk.clone(),
            AgentSettings {
                desk_dir: desk_dir.clone(),
                job_minutes: 30,
                poll_every: Duration::from_secs(5),
            },
        ))
    });
    let runs = OnFirstUse::new(|| Ok(Runs::new(FakeLab::default())));
    let clock = FakeClock::at(1_000);
    let ctx = Context {
        course: &f.course,
        agents: &agents,
        runs: &runs,
        clock: &clock,
        tailor_minutes: 60,
    };
    run_package(&ctx, &f.id).expect("the loop ends")
}

fn finding(section: &str, rule: &str) -> Value {
    json!({
        "document": "theory",
        "section": section,
        "rule": rule,
        "what": format!("{section} breaks {rule}"),
        "fix": "say it plainly",
        "evidence": "line 3",
    })
}

fn none() -> BTreeMap<String, Vec<u8>> {
    BTreeMap::new()
}

/// A repair that rewrites the theory and marks the given conditions fixed.
fn repair(desk: &FakeDesk, text: &str, numbers: &[u32]) {
    let marks: Vec<Value> = numbers
        .iter()
        .map(|n| json!({"number": n, "evidence": "rewrote it"}))
        .collect();
    desk.then(
        "repair",
        json!({"files": ["drafts/theory.md"], "marks": marks}),
        BTreeMap::from([("drafts/theory.md".to_string(), text.as_bytes().to_vec())]),
    );
}

fn close(desk: &FakeDesk, verdicts: Value, findings: Value) {
    desk.then(
        "close",
        json!({"files": [], "verdicts": verdicts, "findings": findings}),
        none(),
    );
}

fn delivered(f: &Fixture, kind: &str) -> String {
    std::fs::read_to_string(
        f.course
            .dir()
            .join(format!("packages/P01/delivered/v1/{kind}.md")),
    )
    .expect("a delivered document")
}

fn conditions(f: &Fixture) -> Vec<package::Condition> {
    Package::open(&f.course, &f.id)
        .expect("open P01")
        .conditions()
}

#[test]
fn a_planted_finding_blocks_delivery_until_fixed() {
    let f = fixture();
    f.desk.then(
        "review",
        json!({"files": [], "findings": [finding("Concept 1", "accuracy")]}),
        none(),
    );
    repair(&f.desk, "# Theory\nA first try.\n", &[1]);
    close(
        &f.desk,
        json!([{"number": 1, "verdict": "still_open", "evidence": "still wrong"}]),
        json!([]),
    );
    repair(&f.desk, "# Theory\nThe fixed text.\n", &[1]);
    close(
        &f.desk,
        json!([{"number": 1, "verdict": "fixed", "evidence": "now right"}]),
        json!([]),
    );
    assert_eq!(run(&f), Outcome::Delivered(1));
    assert_eq!(delivered(&f, "theory"), "# Theory\nThe fixed text.\n");
    let all = conditions(&f);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].status, ConditionStatus::Closed);
    assert_eq!(all[0].tries, 1, "the first closure sent it back");
    let roles = f.desk.roles();
    assert_eq!(roles.iter().filter(|r| *r == "repair").count(), 2);
    assert_eq!(roles.iter().filter(|r| *r == "close").count(), 2);
}

#[test]
fn a_regression_in_a_diff_becomes_a_new_condition() {
    let f = fixture();
    f.desk.then(
        "review",
        json!({"files": [], "findings": [finding("Concept 1", "accuracy")]}),
        none(),
    );
    repair(
        &f.desk,
        "# Theory\nConcept 1 fixed, concept 2 broken.\n",
        &[1],
    );
    close(
        &f.desk,
        json!([{"number": 1, "verdict": "fixed", "evidence": "concept 1 is right"}]),
        json!([{
            "document": "theory",
            "section": "Concept 2",
            "rule": "clarity",
            "what": "concept 2 is now broken",
            "fix": "say it plainly",
            "evidence": "concept 2 broken",
        }]),
    );
    repair(&f.desk, "# Theory\nBoth concepts right.\n", &[2]);
    close(
        &f.desk,
        json!([{"number": 2, "verdict": "fixed", "evidence": "concept 2 is right"}]),
        json!([]),
    );
    assert_eq!(run(&f), Outcome::Delivered(1));
    let all = conditions(&f);
    assert_eq!(all.len(), 2);
    assert_eq!(all[1].finding.rule, "clarity");
    assert!(all.iter().all(|c| c.status == ConditionStatus::Closed));
    assert_eq!(delivered(&f, "theory"), "# Theory\nBoth concepts right.\n");
}

#[test]
fn a_page_finding_blocks_delivery_until_fixed() {
    let f = fixture();
    for _ in 0..3 {
        f.desk.then(
            "write-practical",
            json!({"files": ["drafts/practical.md"]}),
            BTreeMap::from([("drafts/practical.md".to_string(), b"  \n".to_vec())]),
        );
    }
    let (_, mut answers) = testkit::canned("write-answers");
    answers.insert(
        "drafts/practical.md".to_string(),
        b"# Practical\nNow written.\n".to_vec(),
    );
    f.desk.then(
        "repair",
        json!({"files": ["drafts/answers.md", "drafts/practical.md"], "marks": [{"number": 1, "evidence": "wrote it"}]}),
        answers,
    );
    assert_eq!(run(&f), Outcome::Delivered(1));
    let all = conditions(&f);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].finding.source, "page");
    assert_eq!(all[0].finding.document, "practical");
    assert_eq!(all[0].status, ConditionStatus::Closed);
    assert_eq!(delivered(&f, "practical"), "# Practical\nNow written.\n");
}

#[test]
fn a_withdrawal_needs_a_second_reviewer() {
    let f = fixture();
    f.desk.then(
        "review",
        json!({"files": [], "findings": [finding("Concept 1", "accuracy")]}),
        none(),
    );
    repair(&f.desk, "# Theory\nReworded.\n", &[1]);
    close(
        &f.desk,
        json!([{"number": 1, "verdict": "withdraw", "evidence": "the text was right"}]),
        json!([]),
    );
    f.desk.then(
        "second-review",
        json!({"files": [], "opinions": [{"number": 1, "agrees": true, "evidence": "it was right"}]}),
        none(),
    );
    assert_eq!(run(&f), Outcome::Delivered(1));
    assert_eq!(conditions(&f)[0].status, ConditionStatus::Withdrawn);
    assert!(f.desk.roles().contains(&"second-review".to_string()));
}

#[test]
fn a_finding_never_fixed_pauses_after_three_orders() {
    let f = fixture();
    for _ in 0..10 {
        f.desk.then(
            "review",
            json!({"files": [], "findings": [finding("Concept 1", "accuracy")]}),
            none(),
        );
    }
    for n in 0..40 {
        repair(
            &f.desk,
            &format!("# Theory\nTry {n}.\n"),
            &[1, 2, 3, 4, 5, 6],
        );
        close(&f.desk, json!([]), json!([]));
    }
    assert_eq!(run(&f), Outcome::Paused);
    let package = Package::open(&f.course, &f.id).expect("open P01");
    assert_eq!(package.order().number, package::MAX_ORDERS);
    assert_eq!(
        package.pause_record().map(|p| p.kind),
        Some(package::PauseKind::EngineFault)
    );
    assert!(
        !f.course.dir().join("packages/P01/delivered").exists(),
        "nothing was delivered"
    );
}

fn marks(numbers: &[u32], evidence: &str) -> Vec<Value> {
    numbers
        .iter()
        .map(|n| json!({"number": n, "evidence": evidence}))
        .collect()
}

#[test]
fn repaired_code_that_fails_is_a_condition_never_delivered() {
    let f = fixture();
    f.desk.then(
        "review",
        json!({"files": [], "findings": [finding("Concept 1", "accuracy")]}),
        none(),
    );
    f.desk.then(
        "repair",
        json!({"files": ["code/double.py"], "marks": [{"number": 1, "evidence": "changed the code"}]}),
        BTreeMap::from([("code/double.py".to_string(), b"raise SystemExit(1)\n".to_vec())]),
    );
    close(
        &f.desk,
        json!([{"number": 1, "verdict": "fixed", "evidence": "the code changed"}]),
        json!([]),
    );
    let documents = |text: &str| -> BTreeMap<String, Vec<u8>> {
        package::DOCUMENTS
            .iter()
            .map(|kind| {
                (
                    format!("drafts/{kind}.md"),
                    format!("# {kind}\n{text}\n").into_bytes(),
                )
            })
            .collect()
    };
    let mut fixed = documents("prints 6");
    fixed.insert("code/double.py".to_string(), b"print(2 * 3)\n".to_vec());
    f.desk.then(
        "repair",
        json!({"files": fixed.keys().collect::<Vec<_>>(), "marks": marks(&[2, 3, 4, 5], "ran clean")}),
        fixed,
    );
    let refreshed = documents("prints 6 again");
    f.desk.then(
        "repair",
        json!({"files": refreshed.keys().collect::<Vec<_>>(), "marks": marks(&[3, 4, 5], "refreshed")}),
        refreshed,
    );
    let desk = f.desk.clone();
    let desk_dir = f.desk_dir.path().to_path_buf();
    let agents = OnFirstUse::new(move || {
        Ok(Agents::new(
            desk.clone(),
            AgentSettings {
                desk_dir: desk_dir.clone(),
                job_minutes: 30,
                poll_every: Duration::from_secs(5),
            },
        ))
    });
    let runs = OnFirstUse::new(|| {
        Ok(Runs::new(FakeLab {
            exit_codes: std::sync::Mutex::new([0, 0, 1].into_iter().collect()),
            ..FakeLab::default()
        }))
    });
    let clock = FakeClock::at(1_000);
    let ctx = Context {
        course: &f.course,
        agents: &agents,
        runs: &runs,
        clock: &clock,
        tailor_minutes: 60,
    };
    assert_eq!(
        run_package(&ctx, &f.id).expect("the loop ends"),
        Outcome::Delivered(1)
    );
    let all = conditions(&f);
    let failed_run = all
        .iter()
        .find(|c| c.finding.source == "runs")
        .expect("the failing run became a condition");
    assert_eq!(failed_run.status, ConditionStatus::Closed);
    assert!(
        all.iter()
            .any(|c| c.finding.source == package::DEPENDENCY && c.status == ConditionStatus::Closed),
        "documents made from the failing run were refreshed"
    );
    assert_eq!(delivered(&f, "theory"), "# theory\nprints 6 again\n");
}

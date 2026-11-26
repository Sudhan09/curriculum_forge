//! A rewrite order: Plan freezes the stuck parts and why into the brief, and each named part's writer starts anew.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use engine::Outcome;
use package::{Action, Package, Recordings, SessionOutcome, StepOutcome};
use serde_json::Value;
use testkit::FakeLab;

mod watch;

use watch::{Fixture, Posted, fixture, run};

fn jobs(f: &Fixture, role: &str) -> Vec<Posted> {
    f.desk
        .seen
        .lock()
        .expect("the watch list")
        .iter()
        .filter(|p| p.ticket.role == role)
        .cloned()
        .collect()
}

/// Ends the first order with code whose run fails after all three of its sessions.
fn stuck_code(f: &Fixture) {
    let mut package = Package::open(&f.course, &f.id).expect("open P01");
    package
        .apply(StepOutcome::Planned {
            brief: b"{}".to_vec(),
        })
        .expect("plan");
    for session in 1..=3 {
        let code = format!("raise SystemExit({session})\n").into_bytes();
        package
            .apply(StepOutcome::Session(SessionOutcome {
                files: BTreeMap::from([("code/double.py".to_string(), code)]),
            }))
            .expect("the code");
        package
            .apply(StepOutcome::Recorded(Recordings {
                runs: BTreeMap::from([("a".repeat(64), br#"{"exit_code": 1}"#.to_vec())]),
            }))
            .expect("a failed run");
    }
    assert_eq!(package.next_action(), Action::Plan, "the order ended");
}

#[test]
fn a_rewrite_order_plans_again_with_the_stuck_parts_and_why() {
    let f = fixture();
    stuck_code(&f);
    assert_eq!(run(&f, FakeLab::default()), Outcome::Delivered(1));
    let code = jobs(&f, "write-code");
    assert_eq!(code.len(), 1, "the second order writes the code once");
    let brief: Value = serde_json::from_str(&code[0].inputs["brief.json"]).expect("JSON");
    assert_eq!(brief["rewrite"]["order"], 2);
    let parts = brief["rewrite"]["parts"].as_array().expect("the parts");
    assert_eq!(parts.len(), 1, "{parts:?}");
    assert_eq!(parts[0]["part"], "code");
    assert!(
        parts[0]["failed_runs"]
            .to_string()
            .contains("exited with code 1"),
        "{parts:?}"
    );
    let entry: Value = serde_json::from_str(&code[0].inputs["rewrite.json"]).expect("JSON");
    assert_eq!(entry, parts[0]);
    assert!(
        code[0].brief.contains("## Write it new"),
        "{}",
        code[0].brief
    );
    for role in ["write-theory", "write-practical", "write-answers"] {
        for job in jobs(&f, role) {
            assert!(!job.inputs.contains_key("rewrite.json"), "{role}");
            assert!(!job.brief.contains("## Write it new"), "{role}");
        }
    }
    let package = Package::open(&f.course, &f.id).expect("open P01");
    assert_eq!(package.order().number, 2);
}

//! A RecordingId covers every declared input of a run, so a change to any of them names a new recording.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;

use recording::{RecordingInputs, ServiceInput};

/// One named change to a run's inputs.
type Change = (&'static str, fn(&mut RecordingInputs));

fn inputs() -> RecordingInputs {
    RecordingInputs {
        code: BTreeMap::from([("code/main.py".to_string(), "a".repeat(64))]),
        entry: "code/main.py".to_string(),
        arguments: Vec::new(),
        environment: BTreeMap::from([("PYTHONDONTWRITEBYTECODE".to_string(), "1".to_string())]),
        image: "sha256:1".to_string(),
        services: BTreeMap::from([(
            "postgres".to_string(),
            ServiceInput {
                image: "sha256:2".to_string(),
                seed: "c".repeat(64),
            },
        )]),
        recorder: "d".repeat(64),
    }
}

#[test]
fn a_changed_fixture_or_argument_changes_the_id() {
    let id = inputs().id();
    assert_eq!(id, inputs().id(), "the same inputs give the same id");
    assert!(id.len() == 64 && id.chars().all(|c| c.is_ascii_hexdigit()));
    let changes: Vec<Change> = vec![
        ("a fixture", |i| {
            i.code
                .insert("code/fixtures/data.csv".to_string(), "b".repeat(64));
        }),
        ("an argument", |i| i.arguments.push("--fast".to_string())),
        ("the entry", |i| i.entry = "code/other.py".to_string()),
        ("the environment", |i| {
            i.environment.insert("SEED".to_string(), "7".to_string());
        }),
        ("the image", |i| i.image = "sha256:9".to_string()),
        ("a service's seed", |i| {
            if let Some(service) = i.services.get_mut("postgres") {
                service.seed = "e".repeat(64);
            }
        }),
        ("the recorder", |i| i.recorder = "f".repeat(64)),
    ];
    for (what, change) in changes {
        let mut changed = inputs();
        change(&mut changed);
        assert_ne!(changed.id(), id, "{what} changes the id");
    }
}

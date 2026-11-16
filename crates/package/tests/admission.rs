//! The certificate binds every hash it names; Ready lasts only while it holds, and a refusal redoes only what is stale.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

mod common;

use std::collections::BTreeMap;

use common::{merged, open};
use package::admission::{self, Admission, Current};
use package::{Action, AdmissionFacts, Certificate, CheckVersion, Package, Phase, StepOutcome};

const ALL: AdmissionFacts = AdmissionFacts {
    lab_images_present: true,
    runs_replay: true,
    disk_has_room: true,
};

fn versions(implementation_hash: &str) -> BTreeMap<String, CheckVersion> {
    BTreeMap::from([(
        "lines".to_string(),
        CheckVersion {
            implementation_hash: implementation_hash.to_string(),
            rule_data_hash: "r".to_string(),
            mode: "judging".to_string(),
        },
    )])
}

/// A package certified with the lines check at version "i", left Ready.
fn ready() -> (testkit::TempDir, Package) {
    let (dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    package.use_check_versions(versions("i"));
    merged(&mut package, &[("lines", "judging", &[])], Vec::new());
    package.apply(StepOutcome::Accepted).expect("accept");
    let documents = package::DOCUMENTS
        .iter()
        .map(|kind| ((*kind).to_string(), format!("# {kind}\n")))
        .collect();
    let page = page::build(&course, &documents).expect("the page verifies");
    package
        .apply(StepOutcome::Certified { page })
        .expect("certify");
    assert_eq!(package.status().phase, Phase::Ready);
    (dir, package)
}

fn refusal(package: &Package) -> Vec<String> {
    let bytes = package
        .read("admission-refused.json")
        .expect("a refusal record");
    serde_json::from_slice::<package::Refusal>(&bytes)
        .expect("it parses")
        .stale
}

#[test]
fn admission_refused_on_a_stale_certificate_goes_back_to_preparing() {
    let (_dir, mut package) = ready();
    package.request().expect("the learner asks");
    package.use_check_versions(versions("i2"));
    assert_eq!(package.next_action(), Action::Admit);
    package
        .apply(StepOutcome::Admission(ALL))
        .expect("a refusal applies");
    assert_eq!(package.status().phase, Phase::Preparing);
    assert_eq!(refusal(&package), vec!["check lines"]);
    assert!(package.read("certificate.json").is_none());
    assert!(package.read("acceptance.json").is_none());
    assert!(
        package.read("brief.json").is_some(),
        "only what is stale is redone"
    );
    assert_eq!(
        package.next_action(),
        Action::Close,
        "the upgraded check runs again"
    );
}

#[test]
fn ready_only_with_a_certificate_whose_hashes_match() {
    let (_dir, mut package) = ready();
    assert!(package.certificate_holds());
    assert_eq!(package.next_action(), Action::Wait);
    package.use_check_versions(versions("i2"));
    assert!(!package.certificate_holds());
    assert_eq!(
        package.next_action(),
        Action::Admit,
        "a broken certificate is refused even before the learner asks"
    );
}

#[test]
fn runs_that_dont_replay_are_recorded_again() {
    let (_dir, mut package) = ready();
    package.request().expect("the learner asks");
    let facts = AdmissionFacts {
        runs_replay: false,
        ..ALL
    };
    package
        .apply(StepOutcome::Admission(facts))
        .expect("a refusal applies");
    assert_eq!(package.status().phase, Phase::Preparing);
    assert_eq!(package.next_action(), Action::Record);
}

#[test]
fn a_missing_lab_image_pauses_preparation() {
    let (_dir, mut package) = ready();
    package.request().expect("the learner asks");
    let facts = AdmissionFacts {
        lab_images_present: false,
        ..ALL
    };
    package
        .apply(StepOutcome::Admission(facts))
        .expect("a refusal applies");
    assert_eq!(package.status().phase, Phase::Paused);
    assert_eq!(package.next_action(), Action::Paused);
}

#[test]
fn admission_names_a_changed_file_and_a_changed_previous_package() {
    let certificate = Certificate {
        schema: 1,
        package: "P02".to_string(),
        files: BTreeMap::from([("drafts/theory.md".to_string(), "a".to_string())]),
        checks: BTreeMap::new(),
        previous: Some("v1".to_string()),
        evidence: BTreeMap::new(),
    };
    let same = Current {
        files: certificate.files.clone(),
        checks: BTreeMap::new(),
        previous: Some("v1".to_string()),
        evidence: None,
    };
    assert_eq!(
        admission::check(&certificate, &same, &ALL),
        Admission::Admitted
    );
    let changed = Current {
        files: BTreeMap::from([("drafts/theory.md".to_string(), "b".to_string())]),
        previous: Some("v2".to_string()),
        ..same
    };
    assert_eq!(
        admission::check(&certificate, &changed, &ALL),
        Admission::Refused(vec![
            "file drafts/theory.md".to_string(),
            "previous package".to_string()
        ])
    );
}

#[test]
fn runs_that_never_replay_stop_as_a_fault_after_three_refusals() {
    let (dir, mut package) = ready();
    let course = course::Course::open(dir.path()).expect("the course");
    package.request().expect("the learner asks");
    let runs: BTreeMap<String, Vec<u8>> = package
        .state()
        .index
        .keys()
        .filter_map(|p| {
            let id = p.strip_prefix("runs/")?.strip_suffix(".json")?;
            Some((id.to_string(), package.read(p)?))
        })
        .collect();
    let refused = AdmissionFacts {
        runs_replay: false,
        ..ALL
    };
    for round in 1..=package::MAX_REPLAY_REFUSALS {
        assert_eq!(package.next_action(), Action::Admit, "round {round}");
        package
            .apply(StepOutcome::Admission(refused))
            .expect("a refusal applies");
        if round == package::MAX_REPLAY_REFUSALS {
            break;
        }
        package
            .apply(StepOutcome::Recorded(package::Recordings {
                runs: runs.clone(),
            }))
            .expect("record again");
        package.apply(StepOutcome::Accepted).expect("accept");
        let documents = package::DOCUMENTS
            .iter()
            .map(|kind| ((*kind).to_string(), format!("# {kind}\n")))
            .collect();
        let page = page::build(&course, &documents).expect("the page verifies");
        package
            .apply(StepOutcome::Certified { page })
            .expect("certify");
    }
    assert!(matches!(package.next_action(), Action::Fault(_)));
}

#[test]
fn a_missing_lab_never_counts_as_a_replay_that_differs() {
    let (_dir, mut package) = ready();
    package.request().expect("the learner asks");
    package
        .apply(StepOutcome::Admission(AdmissionFacts {
            lab_images_present: false,
            runs_replay: false,
            ..ALL
        }))
        .expect("a refusal applies");
    let refusal: package::Refusal = serde_json::from_slice(
        &package
            .read("admission-refused.json")
            .expect("the refusal record"),
    )
    .expect("it parses");
    assert_eq!(refusal.replay_refusals, 0);
}

fn manifests(hash: &str) -> BTreeMap<String, String> {
    BTreeMap::from([("sessions/manifests".to_string(), hash.to_string())])
}

#[test]
fn a_manifest_changed_after_ready_refuses_admission() {
    let (dir, course, id) = open();
    let mut package = Package::open(&course, &id).expect("open");
    package.use_check_versions(versions("i"));
    package.use_evidence(manifests("m1"));
    merged(&mut package, &[("lines", "judging", &[])], Vec::new());
    package.apply(StepOutcome::Accepted).expect("accept");
    let documents = package::DOCUMENTS
        .iter()
        .map(|kind| ((*kind).to_string(), format!("# {kind}\n")))
        .collect();
    let page = page::build(&course, &documents).expect("the page verifies");
    package
        .apply(StepOutcome::Certified { page })
        .expect("certify");
    assert!(package.certificate_holds());
    package.use_evidence(manifests("m2"));
    assert!(!package.certificate_holds(), "a job's manifest changed");
    assert_eq!(
        package.admission(&ALL),
        Admission::Refused(vec!["evidence sessions/manifests".to_string()])
    );
    drop(dir);
}

//! The No accepted text check: in a proof course, every job's inputs passed the leak scan for its own week.

use serde::Deserialize;

use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "accepted",
    rule: "In a proof course, no agent input holds the target week's accepted text: every job of the package carries \
           the leak scan its inputs passed for that week before it was posted.",
    source: include_str!("accepted.rs"),
    rule_data,
    run,
};

/// The part of a job's manifest.json this check reads.
#[derive(Deserialize)]
struct Manifest {
    leak_scan: Option<LeakScan>,
}

#[derive(Deserialize)]
struct LeakScan {
    week: String,
}

fn rule_data(inputs: &CheckInputs) -> String {
    format!("proof {}", inputs.proof)
}

fn run(inputs: &CheckInputs) -> Vec<CheckFinding> {
    if !inputs.proof {
        return Vec::new();
    }
    let week = inputs
        .plan
        .as_ref()
        .map(|p| p.id.to_uppercase())
        .unwrap_or_default();
    let unscanned: Vec<&str> = inputs
        .manifests
        .iter()
        .filter(|(_, bytes)| {
            serde_json::from_slice::<Manifest>(bytes)
                .ok()
                .and_then(|m| m.leak_scan)
                .is_none_or(|scan| scan.week.to_uppercase() != week)
        })
        .map(|(job, _)| job.as_str())
        .collect();
    if unscanned.is_empty() {
        return Vec::new();
    }
    vec![CheckFinding {
        document: String::new(),
        section: String::new(),
        what: format!(
            "No accepted text: these jobs carry no passing leak scan for {week}: {}",
            unscanned.join(", ")
        ),
        fix: "nothing in the package; post these jobs again with the leak guard on, which the owner checks".to_string(),
    }]
}

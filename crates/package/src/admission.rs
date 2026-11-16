//! Admission: a pure rule over the certificate, what holds now, and the facts the engine gathered.

use std::collections::{BTreeMap, BTreeSet};

use crate::flow::{AdmissionFacts, Certificate};
use crate::stale::CheckVersion;

/// What holds now for the hashes a certificate binds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Current {
    pub files: BTreeMap<String, String>,
    pub checks: BTreeMap<String, CheckVersion>,
    pub previous: Option<String>,
    /// The outside evidence handed in now; None when the engine handed none.
    pub evidence: Option<BTreeMap<String, String>>,
}

/// Admission's answer: admitted, or refused with every stale thing it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Admission {
    Admitted,
    Refused(Vec<String>),
}

/// A stale name for a file whose hash changed.
pub const FILE: &str = "file ";
/// A stale name for a check whose code or rule data changed.
pub const CHECK: &str = "check ";
/// The stale name when the previous package's delivered version changed.
pub const PREVIOUS: &str = "previous package";
/// A stale name for outside evidence, such as the job manifests, whose hash changed.
pub const EVIDENCE: &str = "evidence ";
/// The stale name when a lab image is missing.
pub const LAB: &str = "lab images";
/// The stale name when the recorded runs don't replay on this computer.
pub const RUNS: &str = "recorded runs";
/// The stale name when the disk has no room for the version and its reserve.
pub const DISK: &str = "disk";

/// Admits only when every bound hash still matches and every fact holds; code only, never a model.
pub fn check(certificate: &Certificate, now: &Current, facts: &AdmissionFacts) -> Admission {
    let mut stale: Vec<String> = certificate
        .files
        .iter()
        .filter(|(path, hash)| now.files.get(*path) != Some(*hash))
        .map(|(path, _)| format!("{FILE}{path}"))
        .collect();
    let names: BTreeSet<&String> = certificate.checks.keys().chain(now.checks.keys()).collect();
    stale.extend(
        names
            .into_iter()
            .filter(|name| certificate.checks.get(*name) != now.checks.get(*name))
            .map(|name| format!("{CHECK}{name}")),
    );
    if let Some(evidence) = &now.evidence {
        let names: BTreeSet<&String> = certificate.evidence.keys().chain(evidence.keys()).collect();
        stale.extend(
            names
                .into_iter()
                .filter(|name| certificate.evidence.get(*name) != evidence.get(*name))
                .map(|name| format!("{EVIDENCE}{name}")),
        );
    }
    if certificate.previous != now.previous {
        stale.push(PREVIOUS.to_string());
    }
    for (holds, name) in [
        (facts.lab_images_present, LAB),
        (facts.runs_replay, RUNS),
        (facts.disk_has_room, DISK),
    ] {
        if !holds {
            stale.push(name.to_string());
        }
    }
    if stale.is_empty() {
        Admission::Admitted
    } else {
        Admission::Refused(stale)
    }
}

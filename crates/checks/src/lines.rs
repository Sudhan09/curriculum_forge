//! The Lines check: each document reaches its line target from the course.

use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "lines",
    rule: "Each document reaches the course's line target for it; blank lines don't count.",
    source: include_str!("lines.rs"),
    rule_data,
    run,
};

fn rule_data(inputs: &CheckInputs) -> String {
    format!("{:?}", inputs.line_targets)
}

/// Lines with any text; blank lines don't count toward a target.
fn count(text: &str) -> u32 {
    u32::try_from(text.lines().filter(|line| !line.trim().is_empty()).count()).unwrap_or(u32::MAX)
}

fn run(inputs: &CheckInputs) -> Vec<CheckFinding> {
    let mut findings = Vec::new();
    for (kind, target) in &inputs.line_targets {
        let Some(text) = inputs.document(kind) else {
            findings.push(CheckFinding {
                document: kind.clone(),
                section: String::new(),
                what: format!("the {kind} document is missing"),
                fix: format!("write the {kind} document"),
            });
            continue;
        };
        let lines = count(&text);
        if lines < *target {
            findings.push(CheckFinding {
                document: kind.clone(),
                section: String::new(),
                what: format!("{kind} has {lines} lines; its target is {target}"),
                fix: format!("add {} lines of teaching to {kind}", target - lines),
            });
        }
    }
    findings
}

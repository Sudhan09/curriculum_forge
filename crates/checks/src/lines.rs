//! The Lines check: the Theory and the Practical each hold at most their target from the weekday study days.

use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "lines",
    rule: "The Theory and the Practical each hold at most 500 lines a study day, counting weekdays only, code included; \
           blank lines don't count. A shorter document is no fault: it ends when its content is done, and padding to reach \
           the target is filler. The Answers hold every answer, never padded.",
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
    for kind in ["theory", "practical"] {
        let Some(&target) = inputs.line_targets.get(kind) else {
            continue;
        };
        let finding = |what: String, fix: String| CheckFinding {
            document: kind.to_string(),
            section: String::new(),
            what,
            fix,
        };
        let Some(text) = inputs.document(kind) else {
            findings.push(finding(
                format!("the {kind} document is missing"),
                format!("write the {kind} document"),
            ));
            continue;
        };
        let lines = count(&text);
        if lines > target {
            findings.push(finding(
                format!("{kind} has {lines} lines, past its target of {target}"),
                format!("cut {} lines from {kind} by saying less", lines - target),
            ));
        }
    }
    findings
}

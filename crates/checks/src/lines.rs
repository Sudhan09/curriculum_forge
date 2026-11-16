//! The Lines check: the Theory and the Practical each land within 95% to 105% of their target from the study days.

use crate::{Check, CheckFinding, CheckInputs};

pub(crate) const CHECK: Check = Check {
    name: "lines",
    rule: "The Theory and the Practical each hold 500 lines a study day and 350 a weekend day, code included, within \
           95% to 105%; blank lines don't count, and the Answers hold every answer, never padded.",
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
        let least = (target * 95).div_ceil(100);
        let most = target * 105 / 100;
        if lines < least {
            findings.push(finding(
                format!("{kind} has {lines} lines; its target is {target}, so at least {least}"),
                format!("add {} lines of teaching to {kind}", least - lines),
            ));
        } else if lines > most {
            findings.push(finding(
                format!("{kind} has {lines} lines; its target is {target}, so at most {most}"),
                format!("cut {} lines from {kind} by saying less", lines - most),
            ));
        }
    }
    findings
}

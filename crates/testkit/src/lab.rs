//! FakeLab: answers every lab run at once, writing a canned recording where the recorder would.

use std::fs;
use std::sync::Mutex;

use runs::{Lab, RunError, RunResult, RunSpec};

/// A lab that runs nothing; it records each spec and writes three steps of a doubling script.
#[derive(Debug, Default)]
pub struct FakeLab {
    pub specs: Mutex<Vec<RunSpec>>,
}

const STEPS: &str = "{\"event\": \"call\", \"line\": 1, \"function\": \"double\"}\n\
{\"event\": \"line\", \"line\": 2, \"function\": \"double\"}\n\
{\"event\": \"return\", \"line\": 2, \"function\": \"double\"}\n";

impl Lab for FakeLab {
    fn run(&self, spec: &RunSpec) -> Result<RunResult, RunError> {
        if let Ok(mut specs) = self.specs.lock() {
            specs.push(spec.clone());
        }
        if let Some(out) = spec.mounts.iter().find(|m| m.container == "/out") {
            fs::write(out.host.join("steps.jsonl"), STEPS)
                .map_err(|e| RunError::LabUnavailable(e.to_string()))?;
        }
        Ok(RunResult {
            exit_code: 0,
            stdout: "6\n".to_string(),
            stderr: String::new(),
            timed_out: false,
        })
    }
}

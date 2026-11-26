//! FakeLab: answers every lab run at once, writing a canned recording where the recorder would.

use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use runs::{Lab, LinkCheck, LinkResult, RunError, RunResult, RunSpec};

/// A lab that runs nothing; it records each spec and writes three steps of a doubling script.
#[derive(Debug, Default)]
pub struct FakeLab {
    pub specs: Mutex<Vec<RunSpec>>,
    /// Images this fake computer lacks.
    pub missing: Vec<String>,
    /// Outputs the next runs print, in order; once empty, each run prints 6.
    pub outputs: Mutex<VecDeque<String>>,
    /// How many of the next runs panic, standing in for a bug in forge.
    pub panics: AtomicU32,
    /// Exit codes the next runs end with, in order; once empty, each run exits 0.
    pub exit_codes: Mutex<VecDeque<i32>>,
    /// How many of the next runs write no steps, standing in for a recorder that died.
    pub silent: AtomicU32,
    /// Each run's files under /work when it started, as paths inside /work.
    pub work: Mutex<Vec<Vec<String>>>,
}

/// The files under a folder, as sorted paths inside it.
fn files_under(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(inside) = path.strip_prefix(root) {
                found.push(inside.display().to_string());
            }
        }
    }
    found.sort();
    found
}

const STEPS: &str = "{\"event\": \"call\", \"line\": 1, \"function\": \"double\"}\n\
{\"event\": \"line\", \"line\": 2, \"function\": \"double\"}\n\
{\"event\": \"return\", \"line\": 2, \"function\": \"double\"}\n";

impl Lab for FakeLab {
    fn run(&self, spec: &RunSpec) -> Result<RunResult, RunError> {
        let panicking = self
            .panics
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
            .is_ok();
        assert!(!panicking, "a planted bug in the lab");
        if let Ok(mut specs) = self.specs.lock() {
            specs.push(spec.clone());
        }
        if let (Some(work), Ok(mut seen)) = (
            spec.mounts.iter().find(|m| m.container == "/work"),
            self.work.lock(),
        ) {
            seen.push(files_under(&work.host));
        }
        let silent = self
            .silent
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
            .is_ok();
        if let Some(out) = spec
            .mounts
            .iter()
            .find(|m| m.container == "/out" && !silent)
        {
            fs::write(out.host.join("steps.jsonl"), STEPS)
                .map_err(|e| RunError::LabUnavailable(e.to_string()))?;
        }
        let stdout = self
            .outputs
            .lock()
            .ok()
            .and_then(|mut outputs| outputs.pop_front())
            .unwrap_or_else(|| "6\n".to_string());
        let exit_code = self
            .exit_codes
            .lock()
            .ok()
            .and_then(|mut codes| codes.pop_front())
            .unwrap_or(0);
        Ok(RunResult {
            exit_code,
            stdout,
            stderr: String::new(),
            timed_out: false,
            cut: false,
        })
    }

    fn has_image(&self, image: &str) -> Result<bool, RunError> {
        Ok(!self.missing.iter().any(|m| m == image))
    }
}

/// A link checker that fetches nothing: every link answers 200, and each one asked for is kept.
#[derive(Debug, Default)]
pub struct FakeLinks {
    pub asked: Mutex<Vec<String>>,
}

impl LinkCheck for FakeLinks {
    fn check(&self, url: &str) -> LinkResult {
        if let Ok(mut asked) = self.asked.lock() {
            asked.push(url.to_string());
        }
        LinkResult {
            status: 200,
            ok: true,
        }
    }
}

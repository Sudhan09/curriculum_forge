//! The RecordReport a Record step gives back, and the port that checks a web link.

use std::collections::BTreeMap;
use std::process::{Command, Stdio};

use package::Recordings;
use serde::{Deserialize, Serialize};

/// The schema number of replay/report.json in round 1.
pub const REPORT_SCHEMA: u32 = 1;

/// One given test file's run on the reference build.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestRun {
    pub file: String,
    pub exit_code: i32,
    pub output: String,
    pub timed_out: bool,
}

/// One document sample's run: what the document shows and what the lab printed; no output means it never ran to its end.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SampleRun {
    pub document: String,
    pub line: usize,
    pub kind: String,
    pub code: String,
    pub shown: Option<String>,
    pub output: Option<String>,
    pub failed: bool,
    /// Its output varies between runs, so a check masks the digits.
    #[serde(default)]
    pub varies: bool,
}

/// A web link's answer: its HTTP status, or 0 when nothing answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkResult {
    pub status: u16,
    pub ok: bool,
}

/// What a Record step found: the code's recorded runs, the given tests, every sample's output and every link's answer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordReport {
    pub schema: u32,
    /// Each recorded run's JSON by its RecordingId; kept in runs/, not in the report file.
    #[serde(skip)]
    pub runs: BTreeMap<String, Vec<u8>>,
    pub tests: Vec<TestRun>,
    pub samples: Vec<SampleRun>,
    pub links: BTreeMap<String, LinkResult>,
}

impl RecordReport {
    /// The code's recorded runs, as the package stores them in runs/.
    pub fn recordings(&self) -> Recordings {
        Recordings {
            runs: self.runs.clone(),
        }
    }

    /// Each given test that failed or ran past its time in the lab, by file, with what happened.
    pub fn failed_tests(&self) -> Vec<(String, String)> {
        self.tests
            .iter()
            .filter(|t| t.exit_code != 0 || t.timed_out)
            .map(|t| {
                let what = if t.timed_out {
                    format!("{} ran past its time limit in the lab", t.file)
                } else {
                    format!("{} fails in the lab with exit code {}", t.file, t.exit_code)
                };
                (t.file.clone(), what)
            })
            .collect()
    }

    /// The report's file, replay/report.json, without the runs.
    pub fn to_json(&self) -> Vec<u8> {
        let mut bytes = serde_json::to_vec_pretty(self).unwrap_or_default();
        bytes.push(b'\n');
        bytes
    }

    /// Reads a stored replay/report.json; None when it is missing or in another shape.
    pub fn parse(bytes: &[u8]) -> Option<RecordReport> {
        serde_json::from_slice::<RecordReport>(bytes)
            .ok()
            .filter(|r| r.schema == REPORT_SCHEMA)
    }
}

/// The port that checks one web link; CurlLinks and testkit's FakeLinks fill it.
pub trait LinkCheck: Send + Sync {
    fn check(&self, url: &str) -> LinkResult;
}

/// A shared checker checks the same way, so a test can keep a handle on its fake.
impl<T: LinkCheck> LinkCheck for std::sync::Arc<T> {
    fn check(&self, url: &str) -> LinkResult {
        self.as_ref().check(url)
    }
}

/// Checks a link with curl: redirects followed, 20 seconds at most, http and https only.
#[derive(Clone, Copy, Debug, Default)]
pub struct CurlLinks;

impl LinkCheck for CurlLinks {
    fn check(&self, url: &str) -> LinkResult {
        let status = Command::new("curl")
            .args(["-sS", "-L", "--max-redirs", "5", "--max-time", "20"])
            .args([
                "--proto",
                "=http,https",
                "-o",
                "/dev/null",
                "-w",
                "%{http_code}",
            ])
            .arg(url)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()
            .and_then(|out| {
                String::from_utf8_lossy(&out.stdout)
                    .trim()
                    .parse::<u16>()
                    .ok()
            })
            .unwrap_or(0);
        LinkResult {
            status,
            ok: (200..400).contains(&status),
        }
    }
}

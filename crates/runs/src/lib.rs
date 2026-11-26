//! Runs lesson code and tests in lab containers, records runs and runs the learner's own code.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use course::Course;
use recording::{RecordedRun, RecordingInputs, ServiceInput, Step};
use sha2::{Digest, Sha256};

mod report;
mod samples;

pub use report::{
    CurlLinks, LinkCheck, LinkResult, REPORT_SCHEMA, RecordReport, SampleRun, TestRun,
};
pub use samples::{Found, InputFile, Sample, SampleKind, find};

/// The Python recorder, embedded so every run uses the exact version this forge was built with.
const RECORDER: &str = include_str!("../../../runners/python/recorder.py");

/// Why a lab run could not happen.
#[derive(Debug)]
pub enum RunError {
    /// Neither Docker nor Podman answers.
    ContainerToolMissing,
    /// The lab could not start or its files could not be used.
    LabUnavailable(String),
    /// The recorder's output came back unreadable twice in a row.
    BadRecording(String),
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunError::ContainerToolMissing => write!(f, "Please install or start Docker or Podman"),
            RunError::LabUnavailable(why) => write!(f, "the lab is unavailable: {why}"),
            RunError::BadRecording(why) => write!(f, "the recording came back bad twice: {why}"),
        }
    }
}

impl std::error::Error for RunError {}

/// One folder shared with the container.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mount {
    pub host: PathBuf,
    pub container: String,
    pub read_only: bool,
}

/// One command in a lab container: never any network, and always limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunSpec {
    pub image: String,
    pub command: Vec<String>,
    pub mounts: Vec<Mount>,
    pub workdir: String,
    pub memory_mb: u32,
    pub seconds: u32,
    /// The most its writable folders may hold before the lab stops the run; the lab checks every 20 ms and once more when it ends.
    pub folder_bytes: u64,
}

/// What one lab run gave back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    /// The run passed its run folder's size or printed past its output limit, so it was stopped or its output cut.
    pub cut: bool,
}

/// The environment every lab run gets, and so part of every RecordingId.
const ENVIRONMENT: [(&str, &str); 1] = [("PYTHONDONTWRITEBYTECODE", "1")];

/// The most a lesson run may write to its run folder before the lab stops it.
pub const RUN_FOLDER_BYTES: u64 = 256 * 1024 * 1024;
/// The most of each printed stream the lab keeps.
pub const OUTPUT_BYTES: usize = 1024 * 1024;

/// The most step bytes the recorder writes; past it, the run is marked truncated.
pub const RECORDING_BYTES: u64 = 4 * 1024 * 1024;

/// The port that ContainerLab and testkit's FakeLab fill: run one command in a lab container.
pub trait Lab {
    /// Runs the spec and waits for it, within its time limit.
    fn run(&self, spec: &RunSpec) -> Result<RunResult, RunError>;
    /// Whether this computer already holds the image, without pulling it.
    fn has_image(&self, image: &str) -> Result<bool, RunError>;
}

/// Docker or Podman, called the same way.
#[derive(Clone, Debug)]
pub struct ContainerLab {
    tool: String,
}

static RUN_COUNTER: AtomicU64 = AtomicU64::new(0);

impl ContainerLab {
    /// A lab over a named tool, without asking whether it answers.
    pub fn for_tool(tool: &str) -> ContainerLab {
        ContainerLab {
            tool: tool.to_string(),
        }
    }

    /// Uses the named tool, or finds Podman then Docker when the setting is auto.
    pub fn detect(setting: &str) -> Result<ContainerLab, RunError> {
        let candidates: &[&str] = match setting {
            "podman" => &["podman"],
            "docker" => &["docker"],
            _ => &["podman", "docker"],
        };
        candidates
            .iter()
            .find(|tool| {
                Command::new(tool)
                    .arg("--version")
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .is_ok_and(|s| s.success())
            })
            .map(|tool| ContainerLab {
                tool: (*tool).to_string(),
            })
            .ok_or(RunError::ContainerToolMissing)
    }

    /// Docker runs as root with no capabilities, which can't write the host's folders; so it runs as their owner.
    /// Rootless Podman's root already is the host user.
    fn host_user(&self, spec: &RunSpec) -> Option<String> {
        use std::os::unix::fs::MetadataExt;
        if self.tool != "docker" {
            return None;
        }
        let writable = spec.mounts.iter().find(|m| !m.read_only)?;
        let metadata = fs::metadata(&writable.host).ok()?;
        Some(format!("{}:{}", metadata.uid(), metadata.gid()))
    }

    /// The command line for a spec: no network, read-only root, no capabilities, and the spec's limits.
    pub fn arguments(&self, spec: &RunSpec, name: &str) -> Vec<String> {
        let mut args: Vec<String> = [
            "run",
            "--rm",
            "--name",
            name,
            "--network",
            "none",
            "--read-only",
            "--tmpfs",
            "/tmp",
            "--cap-drop",
            "all",
            "--security-opt",
            "no-new-privileges",
            "--pids-limit",
            "256",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
        for (name, value) in ENVIRONMENT {
            args.push("-e".to_string());
            args.push(format!("{name}={value}"));
        }
        args.push("--memory".to_string());
        args.push(format!("{}m", spec.memory_mb));
        if let Some(user) = self.host_user(spec) {
            args.push("--user".to_string());
            args.push(user);
        }
        for mount in &spec.mounts {
            let mode = if mount.read_only { "ro" } else { "rw" };
            args.push("-v".to_string());
            args.push(format!(
                "{}:{}:{mode}",
                mount.host.display(),
                mount.container
            ));
        }
        args.push("-w".to_string());
        args.push(spec.workdir.clone());
        args.push(spec.image.clone());
        args.extend(spec.command.iter().cloned());
        args
    }
}

impl Lab for ContainerLab {
    fn run(&self, spec: &RunSpec) -> Result<RunResult, RunError> {
        let name = format!(
            "forge-run-{}-{}",
            std::process::id(),
            RUN_COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let mut child = Command::new(&self.tool)
            .args(self.arguments(spec, &name))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| RunError::LabUnavailable(e.to_string()))?;
        let stdout = drain(child.stdout.take());
        let stderr = drain(child.stderr.take());
        let limit = Duration::from_secs(u64::from(spec.seconds));
        let started = Instant::now();
        let mut timed_out = false;
        let over = || {
            spec.mounts
                .iter()
                .filter(|m| !m.read_only)
                .map(|m| folder_bytes(&m.host))
                .sum::<u64>()
                > spec.folder_bytes
        };
        let status = loop {
            if let Some(status) = child
                .try_wait()
                .map_err(|e| RunError::LabUnavailable(e.to_string()))?
            {
                break Some(status);
            }
            timed_out = started.elapsed() > limit;
            if timed_out || over() {
                let _killed = Command::new(&self.tool).args(["kill", &name]).output();
                let _stopped = Command::new(&self.tool).args(["rm", "-f", &name]).output();
                let _ended = child.kill();
                break child.wait().ok();
            }
            thread::sleep(Duration::from_millis(20));
        };
        let full = over();
        let (stdout, stdout_cut) = stdout.join().unwrap_or_default();
        let (stderr, stderr_cut) = stderr.join().unwrap_or_default();
        Ok(RunResult {
            exit_code: status.and_then(|s| s.code()).unwrap_or(-1),
            stdout,
            stderr,
            timed_out,
            cut: full || stdout_cut || stderr_cut,
        })
    }

    fn has_image(&self, image: &str) -> Result<bool, RunError> {
        Command::new(&self.tool)
            .args(["image", "inspect", image])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
            .map_err(|e| RunError::LabUnavailable(e.to_string()))
    }
}

/// Reads a child's output on its own thread, so a full pipe never stalls the run; it keeps OUTPUT_BYTES at most.
fn drain(pipe: Option<impl Read + Send + 'static>) -> thread::JoinHandle<(String, bool)> {
    thread::spawn(move || {
        let (mut text, mut cut) = (Vec::new(), false);
        let mut chunk = [0u8; 64 * 1024];
        if let Some(mut pipe) = pipe {
            while let Ok(n) = pipe.read(&mut chunk) {
                let Some(read) = chunk.get(..n).filter(|r| !r.is_empty()) else {
                    break;
                };
                let room = OUTPUT_BYTES.saturating_sub(text.len());
                cut |= read.len() > room;
                text.extend_from_slice(read.get(..room.min(read.len())).unwrap_or_default());
            }
        }
        (String::from_utf8_lossy(&text).into_owned(), cut)
    })
}

/// The bytes the plain files under a folder hold, without following links.
fn folder_bytes(folder: &Path) -> u64 {
    let mut total = 0;
    let mut stack = vec![folder.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            match entry.metadata() {
                Ok(m) if m.is_dir() => stack.push(entry.path()),
                Ok(m) => total += m.len(),
                Err(_) => {}
            }
        }
    }
    total
}

/// A run's output file, when it is a plain file of at most limit bytes; never a link, pipe or folder.
fn read_out(path: &Path, limit: u64) -> Option<Vec<u8>> {
    use std::os::unix::fs::MetadataExt;
    let named = fs::symlink_metadata(path)
        .ok()
        .filter(fs::Metadata::is_file)?;
    let file = fs::File::open(path).ok()?;
    let opened = file.metadata().ok()?;
    if !opened.is_file() || (opened.dev(), opened.ino()) != (named.dev(), named.ino()) {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= limit).then_some(bytes)
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A scratch folder for one run, deleted when dropped.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _removed = fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), RunError> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| RunError::LabUnavailable(e.to_string()))?;
    }
    fs::write(path, bytes).map_err(|e| RunError::LabUnavailable(e.to_string()))
}

/// Records lesson code in its lab and replays its outputs.
pub struct Runs<L: Lab> {
    lab: L,
    links: Box<dyn LinkCheck>,
}

/// One lab run's folders: the reference build at /code, forge's files at /forge, a writable /work and /out.
struct Stage {
    scratch: Scratch,
}

impl Stage {
    /// Writes the code and forge's files into a fresh scratch folder.
    fn new(code: &BTreeMap<String, Vec<u8>>, forge: &[(&str, &[u8])]) -> Result<Stage, RunError> {
        let scratch = Scratch(std::env::temp_dir().join(format!(
            "forge-record-{}-{}",
            std::process::id(),
            RUN_COUNTER.fetch_add(1, Ordering::Relaxed)
        )));
        for (path, bytes) in code {
            if let Some(relative) = path.strip_prefix("code/") {
                write(&scratch.0.join("code").join(relative), bytes)?;
            }
        }
        for (name, bytes) in forge {
            write(&scratch.0.join("forge").join(name), bytes)?;
        }
        for folder in ["code", "forge", "work", "out"] {
            fs::create_dir_all(scratch.0.join(folder))
                .map_err(|e| RunError::LabUnavailable(e.to_string()))?;
        }
        Ok(Stage { scratch })
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.scratch.0.join(relative)
    }

    /// The spec for a command in this stage, from the given folder, within the given seconds.
    fn spec(
        &self,
        course: &Course,
        image: &str,
        command: &[&str],
        workdir: &str,
        seconds: u32,
    ) -> RunSpec {
        let mount = |folder: &str, read_only: bool| Mount {
            host: self.path(folder),
            container: format!("/{folder}"),
            read_only,
        };
        RunSpec {
            image: image.to_string(),
            command: command.iter().map(|s| (*s).to_string()).collect(),
            mounts: vec![
                mount("code", true),
                mount("forge", true),
                mount("work", false),
                mount("out", false),
            ],
            workdir: workdir.to_string(),
            memory_mb: course.lab().memory_mb,
            seconds,
            folder_bytes: RUN_FOLDER_BYTES,
        }
    }
}

/// How many characters of a failed given test's output its writer is shown: the end, where pytest sums up.
const TEST_END: usize = 3000;

/// The search path lesson code gets, so samples and tests import the reference build's own modules.
const PYTHONPATH: &str = "PYTHONPATH=/code/src:/code";

/// Runs pytest on one test file: imported with -P before the lesson's folders join the path, so lesson code never stands in for it.
const GIVEN_TEST: &str = "import sys, pytest; sys.path[0:0] = ['/code/src', '/code']; \
sys.exit(pytest.main(['-q', '-p', 'no:cacheprovider', sys.argv[1]]))";

/// The Python samples runner, embedded like the recorder.
const SAMPLES: &str = include_str!("../../../runners/python/samples.py");

impl<L: Lab> Runs<L> {
    /// Makes the runs part over one lab, checking web links with curl.
    pub fn new(lab: L) -> Runs<L> {
        Runs::with_links(lab, Box::new(CurlLinks))
    }

    /// Makes the runs part over one lab and one link checker.
    pub fn with_links(lab: L, links: Box<dyn LinkCheck>) -> Runs<L> {
        Runs { lab, links }
    }

    /// The lab this runs part uses.
    pub fn lab(&self) -> &L {
        &self.lab
    }

    /// Whether every image the course's lab names is on this computer.
    pub fn images_present(&self, course: &Course) -> Result<bool, RunError> {
        for image in course.lab().images.values() {
            if !self.lab.has_image(image)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether recording the code again on this computer gives exactly the recorded runs, by recording id.
    pub fn replays(
        &self,
        course: &Course,
        code: &BTreeMap<String, Vec<u8>>,
        recorded: &BTreeMap<String, Vec<u8>>,
    ) -> Result<bool, RunError> {
        let fresh = self.record_runs(course, code)?;
        Ok(fresh.len() == recorded.len()
            && fresh.iter().all(|(id, bytes)| {
                let old = recorded.get(id).and_then(|b| RecordedRun::parse(b).ok());
                let new = RecordedRun::parse(bytes).ok();
                old.zip(new).is_some_and(|(old, new)| old.replays_as(&new))
            }))
    }

    /// The code's runs for a Record step: recorded a second time to prove they replay, with every given test passing.
    pub fn record_code(
        &self,
        course: &Course,
        snapshot: &BTreeMap<String, Vec<u8>>,
    ) -> Result<BTreeMap<String, Vec<u8>>, RunError> {
        let runs = self.record_runs(course, snapshot)?;
        let parsed = |bytes: &Vec<u8>| RecordedRun::parse(bytes).ok();
        if runs
            .values()
            .any(|b| parsed(b).is_none_or(|run| run.exit_code != 0))
        {
            return Ok(runs);
        }
        let code = code_of(snapshot);
        let again = self.record_runs(course, &code)?;
        let change = runs.iter().find_map(|(id, bytes)| {
            let first = parsed(bytes)?;
            let Some(second) = again.get(id).and_then(parsed) else {
                return Some((first.entry, "the second run could not be read".to_string()));
            };
            first
                .difference(&second)
                .map(|change| (first.entry, change))
        });
        if let Some((script, change)) = change {
            return Err(RunError::BadRecording(format!(
                "the run of {script} came out differently when forge ran it a second time: {change}. Forge delivers \
only a run that replays exactly, so nothing a recorded script runs may read the real clock, an unseeded random number \
or anything else that changes between runs: pass it a fake clock and fixed values"
            )));
        }
        let image = python_image(course)?;
        for file in code.keys().filter(|path| is_given_test(path)) {
            let test = self.given_test(course, image, &code, file)?;
            if test.exit_code != 0 || test.timed_out {
                let end: String = test.output.chars().rev().take(TEST_END).collect();
                return Err(RunError::BadRecording(format!(
                    "the given test {file} fails in forge's lab, where no test may wait on real time or the \
network. Its output ends: {}",
                    end.chars().rev().collect::<String>()
                )));
            }
        }
        Ok(runs)
    }

    /// Records the snapshot's code, runs its given tests and every document sample, and checks each web link once.
    pub fn record_package(
        &self,
        course: &Course,
        snapshot: &BTreeMap<String, Vec<u8>>,
    ) -> Result<RecordReport, RunError> {
        let image = python_image(course)?;
        let code = code_of(snapshot);
        let earlier = snapshot
            .get(package::REPORT)
            .and_then(|b| RecordReport::parse(b))
            .unwrap_or_default();
        let mut report = RecordReport {
            schema: REPORT_SCHEMA,
            runs: self.record_runs(course, snapshot)?,
            ..RecordReport::default()
        };
        for file in code.keys().filter(|path| is_given_test(path)) {
            report
                .tests
                .push(self.given_test(course, image, &code, file)?);
        }
        for (document, text) in snapshot
            .iter()
            .filter(|(path, _)| path.starts_with("drafts/") && path.ends_with(".md"))
        {
            let found = samples::find(&String::from_utf8_lossy(text));
            report
                .samples
                .extend(self.run_samples(course, image, &code, document, &found)?);
            for link in found.links {
                let result = report
                    .links
                    .get(&link)
                    .or_else(|| earlier.links.get(&link))
                    .copied()
                    .unwrap_or_else(|| self.links.check(&link));
                report.links.insert(link, result);
            }
        }
        Ok(report)
    }

    /// The code's recorded runs, its entry's and each bug drill's, reusing a recording whose inputs are unchanged.
    pub fn record_runs(
        &self,
        course: &Course,
        snapshot: &BTreeMap<String, Vec<u8>>,
    ) -> Result<BTreeMap<String, Vec<u8>>, RunError> {
        let image = python_image(course)?;
        let code = code_of(snapshot);
        let entry = entry_script(&code).ok_or_else(|| {
            RunError::BadRecording(
                "the code has no entry: no code/main.py and no script outside a package"
                    .to_string(),
            )
        })?;
        let mut runs = BTreeMap::new();
        for script in std::iter::once(entry).chain(code.keys().filter(|path| is_drill(path))) {
            let (id, run) = self.record_script(course, image, snapshot, &code, script)?;
            runs.insert(id, run);
        }
        Ok(runs)
    }

    /// One script's recorded run by its id: the snapshot's while its inputs are unchanged, else made again once if bad.
    fn record_script(
        &self,
        course: &Course,
        image: &str,
        snapshot: &BTreeMap<String, Vec<u8>>,
        code: &BTreeMap<String, Vec<u8>>,
        entry: &str,
    ) -> Result<(String, Vec<u8>), RunError> {
        let inputs = RecordingInputs {
            code: code.iter().map(|(p, b)| (p.clone(), hash(b))).collect(),
            entry: entry.to_string(),
            arguments: Vec::new(),
            environment: ENVIRONMENT
                .iter()
                .map(|(n, v)| ((*n).to_string(), (*v).to_string()))
                .collect(),
            image: digest(image),
            services: course
                .lab()
                .services
                .iter()
                .map(|(name, service)| {
                    let input = ServiceInput {
                        image: digest(&service.image),
                        seed: String::new(),
                    };
                    (name.clone(), input)
                })
                .collect(),
            recorder: hash(RECORDER.as_bytes()),
        };
        let id = inputs.id();
        if let Some(kept) = snapshot
            .get(&format!("runs/{id}.json"))
            .filter(|b| RecordedRun::parse(b).is_ok_and(|run| run.recording_id == id))
        {
            return Ok((id, kept.clone()));
        }
        let first = self.record_once(course, image, code, entry, &id)?;
        let run = match first {
            Ok(run) => run,
            Err(_) => self
                .record_once(course, image, code, entry, &id)?
                .map_err(|bad| RunError::BadRecording(bad.0))?,
        };
        Ok((id, run.to_json().into_bytes()))
    }

    /// One lab run of the entry script under the recorder; the inner error says its steps came back unreadable.
    fn record_once(
        &self,
        course: &Course,
        image: &str,
        code: &BTreeMap<String, Vec<u8>>,
        entry: &str,
        id: &str,
    ) -> Result<Result<RecordedRun, recording::BadRecording>, RunError> {
        let stage = Stage::new(code, &[("recorder.py", RECORDER.as_bytes())])?;
        let script = format!("/code/{}", entry.trim_start_matches("code/"));
        let limit = RECORDING_BYTES.to_string();
        let command = [
            "python",
            "/forge/recorder.py",
            "--out",
            "/out/steps.jsonl",
            "--limit-bytes",
            &limit,
            "--root",
            "/code",
            &script,
        ];
        let spec = stage.spec(course, image, &command, "/code", course.lab().run_seconds);
        let result = self.lab.run(&spec)?;
        let Some(steps_bytes) =
            read_out(&stage.path("out/steps.jsonl"), 2 * RECORDING_BYTES).filter(|b| !b.is_empty())
        else {
            return Ok(Err(recording::BadRecording(
                "the recorder left no steps".to_string(),
            )));
        };
        let steps = match Step::parse_lines(&steps_bytes) {
            Ok(steps) if steps.is_empty() => {
                return Ok(Err(recording::BadRecording(
                    "the recorder left no steps".to_string(),
                )));
            }
            Ok(steps) => steps,
            Err(bad) => return Ok(Err(bad)),
        };
        Ok(Ok(RecordedRun {
            schema: recording::SCHEMA,
            recording_id: id.to_string(),
            code_file: entry.to_string(),
            code_hash: hash(code.get(entry).map(Vec::as_slice).unwrap_or_default()),
            entry: entry.to_string(),
            image_digest: digest(image),
            steps,
            output: result.stdout,
            exit_code: if result.timed_out {
                124
            } else {
                result.exit_code
            },
            truncated: result.cut
                || fs::symlink_metadata(stage.path("out/steps.jsonl.truncated")).is_ok(),
        }))
    }

    /// One given test file run with the image's pytest on the reference build, within the lab's test seconds.
    fn given_test(
        &self,
        course: &Course,
        image: &str,
        code: &BTreeMap<String, Vec<u8>>,
        file: &str,
    ) -> Result<TestRun, RunError> {
        let stage = Stage::new(code, &[])?;
        let path = format!("/{file}");
        let command = ["python", "-P", "-c", GIVEN_TEST, &path];
        let spec = stage.spec(course, image, &command, "/code", course.lab().test_seconds);
        let result = self.lab.run(&spec)?;
        Ok(TestRun {
            file: file.to_string(),
            exit_code: result.exit_code,
            output: result.stdout + &result.stderr,
            timed_out: result.timed_out,
        })
    }

    /// Runs one document's samples: sessions and scripts in one lab run, each command in its own.
    fn run_samples(
        &self,
        course: &Course,
        image: &str,
        code: &BTreeMap<String, Vec<u8>>,
        document: &str,
        found: &samples::Found,
    ) -> Result<Vec<SampleRun>, RunError> {
        let mut runs: Vec<SampleRun> = found
            .samples
            .iter()
            .map(|sample| SampleRun {
                document: document.to_string(),
                line: sample.line,
                kind: match sample.kind {
                    SampleKind::Session(_) => "session",
                    SampleKind::Script => "script",
                    SampleKind::Command { .. } => "command",
                }
                .to_string(),
                code: sample.code.clone(),
                shown: sample.shown.clone(),
                output: None,
                failed: true,
                varies: sample.varies,
            })
            .collect();
        let inputs_of = |section: usize| {
            found
                .inputs
                .iter()
                .filter(move |f| f.section == section)
                .map(|f| (f.name.as_str(), f.text.as_bytes()))
        };
        let mut sections: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (i, sample) in found.samples.iter().enumerate() {
            let SampleKind::Command { file, command } = &sample.kind else {
                sections.entry(sample.section).or_default().push(i);
                continue;
            };
            if !samples::is_plain_name(file) {
                continue;
            }
            let stage = Stage::new(code, &[])?;
            let files = inputs_of(sample.section).chain([(file.as_str(), sample.code.as_bytes())]);
            if files
                .map(|(name, bytes)| write(&stage.path("work").join(name), bytes))
                .any(|written| written.is_err())
            {
                continue;
            }
            let shell = format!("exec 2>&1\n{command}");
            let spec = stage.spec(
                course,
                image,
                &["env", PYTHONPATH, "sh", "-c", &shell],
                "/work",
                course.lab().run_seconds,
            );
            let result = self.lab.run(&spec)?;
            if !result.timed_out {
                runs[i].failed = result.exit_code != 0 || result.cut;
                runs[i].output = Some(result.stdout);
            }
        }
        if sections.is_empty() {
            return Ok(runs);
        }
        let plan: Vec<serde_json::Value> = sections
            .iter()
            .map(|(section, pieces)| {
                let pieces: Vec<serde_json::Value> = pieces
                    .iter()
                    .map(|&i| match &found.samples[i].kind {
                        SampleKind::Session(statements) => {
                            serde_json::json!({"kind": "session", "statements": statements})
                        }
                        _ => serde_json::json!({"kind": "script", "code": found.samples[i].code}),
                    })
                    .collect();
                serde_json::json!({"folder": format!("/work/{section}"), "pieces": pieces})
            })
            .collect();
        let plan = serde_json::to_vec(&plan).unwrap_or_default();
        let stage = Stage::new(
            code,
            &[("samples.py", SAMPLES.as_bytes()), ("plan.json", &plan)],
        )?;
        for section in sections.keys() {
            let folder = stage.path("work").join(section.to_string());
            fs::create_dir_all(&folder).map_err(|e| RunError::LabUnavailable(e.to_string()))?;
            for (name, bytes) in inputs_of(*section) {
                let _unwritable = write(&folder.join(name), bytes);
            }
        }
        let command = [
            "python",
            "/forge/samples.py",
            "/forge/plan.json",
            "/out/samples.jsonl",
            "/code/src",
            "/code",
        ];
        let spec = stage.spec(course, image, &command, "/work", course.lab().run_seconds);
        self.lab.run(&spec)?;
        let done = read_out(&stage.path("out/samples.jsonl"), RUN_FOLDER_BYTES).unwrap_or_default();
        let order: Vec<&Vec<usize>> = sections.values().collect();
        for line in String::from_utf8_lossy(&done).lines() {
            let Ok(result) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            let at = |key: &str| result[key].as_u64().and_then(|n| usize::try_from(n).ok());
            let Some(&i) = at("section")
                .and_then(|s| order.get(s))
                .zip(at("piece"))
                .and_then(|(pieces, p)| pieces.get(p))
            else {
                continue;
            };
            let cut = result["cut"].as_bool().unwrap_or(false);
            if let SampleKind::Session(statements) = &found.samples[i].kind {
                let outputs = result["outputs"].as_array().cloned().unwrap_or_default();
                runs[i].output = Some(transcript(statements, &outputs));
                runs[i].failed = cut;
            } else {
                runs[i].output = result["output"].as_str().map(str::to_string);
                runs[i].failed = cut || result["failed"].as_bool().unwrap_or(true);
            }
        }
        Ok(runs)
    }
}

/// A session as the terminal shows it: each statement after its prompts, then what it printed.
fn transcript(statements: &[String], outputs: &[serde_json::Value]) -> String {
    let mut text = String::new();
    for (statement, output) in statements.iter().zip(outputs) {
        for (n, line) in statement.lines().enumerate() {
            let prompt = if n == 0 { ">>>" } else { "..." };
            text.push_str(format!("{prompt} {line}").trim_end());
            text.push('\n');
        }
        text.push_str(output.as_str().unwrap_or_default());
    }
    text
}

/// The course's Python image.
fn python_image(course: &Course) -> Result<&str, RunError> {
    course
        .lab()
        .images
        .get("python")
        .map(String::as_str)
        .ok_or_else(|| {
            RunError::LabUnavailable("the course's lab names no python image".to_string())
        })
}

/// The snapshot's code/ files.
fn code_of(snapshot: &BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Vec<u8>> {
    snapshot
        .iter()
        .filter(|(path, _)| path.starts_with("code/"))
        .map(|(path, bytes)| (path.clone(), bytes.clone()))
        .collect()
}

/// Whether a code file is one of the Practical's bug drills, which the lab records beside the entry.
fn is_drill(path: &str) -> bool {
    path.starts_with("code/drills/") && path.ends_with(".py")
}

/// Whether a code file is one of the Practical's given tests.
fn is_given_test(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    path.starts_with("code/tests/") && name.starts_with("test_") && name.ends_with(".py")
}

/// An image's digest, or the whole reference when it isn't pinned by one.
fn digest(image: &str) -> String {
    image
        .split_once('@')
        .map_or_else(|| image.to_string(), |(_, d)| d.to_string())
}

/// The script a package runs: code/main.py, else a script outside any package folder; never a module alone.
fn entry_script(code: &BTreeMap<String, Vec<u8>>) -> Option<&String> {
    let in_package = |path: &str| {
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        code.contains_key(&format!("{folder}/__init__.py"))
    };
    let main = code.keys().find(|path| *path == "code/main.py");
    main.or_else(|| {
        code.keys().find(|path| {
            let name = path.rsplit('/').next().unwrap_or_default();
            path.ends_with(".py")
                && name != "__init__.py"
                && !name.starts_with("test_")
                && !path.contains("/tests/")
                && !is_drill(path)
                && !in_package(path)
        })
    })
}

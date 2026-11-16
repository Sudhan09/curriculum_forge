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
use package::Recordings;
use recording::{RecordedRun, RecordingInputs, ServiceInput, Step};
use sha2::{Digest, Sha256};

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
    /// The most its writable folders may hold before the lab stops the run; the lab checks every 20 ms.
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
        let (mut timed_out, mut full) = (false, false);
        let status = loop {
            if let Some(status) = child
                .try_wait()
                .map_err(|e| RunError::LabUnavailable(e.to_string()))?
            {
                break Some(status);
            }
            timed_out = started.elapsed() > limit;
            full = spec
                .mounts
                .iter()
                .filter(|m| !m.read_only)
                .map(|m| folder_bytes(&m.host))
                .sum::<u64>()
                > spec.folder_bytes;
            if timed_out || full {
                let _killed = Command::new(&self.tool).args(["kill", &name]).output();
                let _stopped = Command::new(&self.tool).args(["rm", "-f", &name]).output();
                let _ended = child.kill();
                break child.wait().ok();
            }
            thread::sleep(Duration::from_millis(20));
        };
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
}

impl<L: Lab> Runs<L> {
    /// Makes the runs part over one lab.
    pub fn new(lab: L) -> Runs<L> {
        Runs { lab }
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
        let fresh = self.record_package(course, code)?;
        Ok(fresh.runs.len() == recorded.len()
            && fresh.runs.iter().all(|(id, bytes)| {
                let old = recorded.get(id).and_then(|b| RecordedRun::parse(b).ok());
                let new = RecordedRun::parse(bytes).ok();
                old.zip(new).is_some_and(|(old, new)| old.replays_as(&new))
            }))
    }

    /// Records the snapshot's entry script, reusing the snapshot's runs/ recording when its inputs are unchanged.
    pub fn record_package(
        &self,
        course: &Course,
        snapshot: &BTreeMap<String, Vec<u8>>,
    ) -> Result<Recordings, RunError> {
        let image = course.lab().images.get("python").ok_or_else(|| {
            RunError::LabUnavailable("the course's lab names no python image".to_string())
        })?;
        let code: BTreeMap<String, Vec<u8>> = snapshot
            .iter()
            .filter(|(path, _)| path.starts_with("code/"))
            .map(|(path, bytes)| (path.clone(), bytes.clone()))
            .collect();
        let entry = entry_script(&code).ok_or_else(|| {
            RunError::LabUnavailable("the package has no Python script".to_string())
        })?;
        let inputs = RecordingInputs {
            code: code.iter().map(|(p, b)| (p.clone(), hash(b))).collect(),
            entry: entry.clone(),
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
            return Ok(Recordings {
                runs: BTreeMap::from([(id, kept.clone())]),
            });
        }
        let first = self.record_once(course, image, &code, entry, &id)?;
        let run = match first {
            Ok(run) => run,
            Err(_) => self
                .record_once(course, image, &code, entry, &id)?
                .map_err(|bad| RunError::BadRecording(bad.0))?,
        };
        Ok(Recordings {
            runs: BTreeMap::from([(id, run.to_json().into_bytes())]),
        })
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
        write(&scratch.0.join("forge/recorder.py"), RECORDER.as_bytes())?;
        fs::create_dir_all(scratch.0.join("out"))
            .map_err(|e| RunError::LabUnavailable(e.to_string()))?;
        let script = entry.trim_start_matches("code/");
        let spec = RunSpec {
            image: image.to_string(),
            command: [
                "python",
                "/forge/recorder.py",
                "--out",
                "/out/steps.jsonl",
                "--limit-bytes",
                &RECORDING_BYTES.to_string(),
                &format!("/code/{script}"),
            ]
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
            mounts: vec![
                Mount {
                    host: scratch.0.join("code"),
                    container: "/code".to_string(),
                    read_only: true,
                },
                Mount {
                    host: scratch.0.join("forge"),
                    container: "/forge".to_string(),
                    read_only: true,
                },
                Mount {
                    host: scratch.0.join("out"),
                    container: "/out".to_string(),
                    read_only: false,
                },
            ],
            workdir: "/code".to_string(),
            memory_mb: course.lab().memory_mb,
            seconds: course.lab().run_seconds,
            folder_bytes: RUN_FOLDER_BYTES,
        };
        let result = self.lab.run(&spec)?;
        let steps_bytes = fs::read(scratch.0.join("out/steps.jsonl")).unwrap_or_default();
        let steps = match Step::parse_lines(&steps_bytes) {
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
            truncated: result.cut || scratch.0.join("out/steps.jsonl.truncated").exists(),
        }))
    }
}

/// An image's digest, or the whole reference when it isn't pinned by one.
fn digest(image: &str) -> String {
    image
        .split_once('@')
        .map_or_else(|| image.to_string(), |(_, d)| d.to_string())
}

/// The script a package runs: code/main.py, else the first source file that is neither an __init__.py nor a test.
fn entry_script(code: &BTreeMap<String, Vec<u8>>) -> Option<&String> {
    let main = code.keys().find(|path| *path == "code/main.py");
    main.or_else(|| {
        code.keys().find(|path| {
            let name = path.rsplit('/').next().unwrap_or_default();
            path.starts_with("code/")
                && path.ends_with(".py")
                && name != "__init__.py"
                && !name.starts_with("test_")
                && !path.contains("/tests/")
        })
    })
}

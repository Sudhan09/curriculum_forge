//! The course's lab image: its pinned Python image with pytest and the tools of every week so far, built once by hand.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use course::{Course, PackageId};
use serde_json::Value;

/// The test tools every lab image holds, each at least two weeks old when pinned.
pub const TEST_TOOLS: [&str; 2] = ["pytest==9.2.0", "pytest-asyncio==1.4.1"];

/// Why the lab image can't be made.
#[derive(Debug)]
pub struct LabError(pub String);

impl fmt::Display for LabError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for LabError {}

/// One requirement pinned to one version, such as `httpx[http2]==0.28.1`.
struct Pin {
    name: String,
    extras: BTreeSet<String>,
    version: String,
}

impl Pin {
    /// Reads a pin whose name, extras and version are each plain words, or None.
    fn parse(text: &str) -> Option<Pin> {
        let (head, version) = text.split_once("==")?;
        let (name, extras) = match head.split_once('[') {
            Some((name, rest)) => (
                name,
                rest.strip_suffix(']')?
                    .split(',')
                    .map(|extra| extra.trim().to_lowercase())
                    .collect(),
            ),
            None => (head, BTreeSet::new()),
        };
        let word = |text: &str| {
            text.starts_with(|c: char| c.is_ascii_alphanumeric())
                && text
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".+_-!".contains(c))
        };
        (word(name) && word(version) && extras.iter().all(|extra: &String| word(extra))).then(
            || Pin {
                name: name.to_string(),
                extras,
                version: version.to_string(),
            },
        )
    }

    /// The library's name as pip compares names.
    fn library(&self) -> String {
        self.name.to_lowercase().replace(['_', '.'], "-")
    }

    /// The requirement as pip reads it.
    fn requirement(&self) -> String {
        if self.extras.is_empty() {
            return format!("{}=={}", self.name, self.version);
        }
        let extras: Vec<&str> = self.extras.iter().map(String::as_str).collect();
        format!("{}[{}]=={}", self.name, extras.join(","), self.version)
    }
}

/// The Containerfile: the course's Python image with the test tools and the tools of each week up to `through`.
pub fn recipe(course: &Course, through: &PackageId) -> Result<String, LabError> {
    let base = course
        .lab()
        .images
        .get("python")
        .ok_or_else(|| LabError("the course's lab names no python image".to_string()))?;
    let mut pins: BTreeMap<String, (Pin, String)> = TEST_TOOLS
        .iter()
        .filter_map(|text| Pin::parse(text))
        .map(|pin| (pin.library(), (pin, "the lab".to_string())))
        .collect();
    for entry in course.curriculum() {
        let week = PackageId::parse(course, &entry.id).map_err(|e| LabError(e.to_string()))?;
        let tools = course
            .week_plan(&week)
            .and_then(|plan| plan.tools.clone())
            .unwrap_or_default();
        for tool in tools {
            let Some(pin) = Pin::parse(&tool.replace(' ', "")) else {
                return Err(LabError(format!(
                    "{week}'s tool {tool} isn't pinned to one version, such as numpy==2.5.3"
                )));
            };
            match pins.get_mut(&pin.library()) {
                Some((held, by)) if held.version != pin.version => {
                    return Err(LabError(format!(
                        "{by} pins {} and {week} pins {}; one lab can't hold both",
                        held.requirement(),
                        pin.requirement()
                    )));
                }
                Some((held, _)) => held.extras.extend(pin.extras),
                None => {
                    pins.insert(pin.library(), (pin, week.to_string()));
                }
            }
        }
        if entry.id == through.as_str() {
            break;
        }
    }
    let mut command: Vec<String> = ["pip", "install", "--no-cache-dir", "--only-binary=:all:"]
        .iter()
        .map(|word| (*word).to_string())
        .collect();
    command.extend(pins.values().map(|(pin, _)| pin.requirement()));
    let run = serde_json::to_string(&command).unwrap_or_default();
    Ok(format!(
        "FROM {base}\nENV PIP_DISABLE_PIP_VERSION_CHECK=1\nRUN {run}\n"
    ))
}

/// Writes the image as the lab's Python image in the course's design/labs/lab.json, leaving the rest as it was.
pub fn pin(course_dir: &Path, image: &str) -> Result<(), LabError> {
    let file = course_dir.join("design/labs/lab.json");
    let text =
        std::fs::read_to_string(&file).map_err(|e| LabError(format!("{}: {e}", file.display())))?;
    let mut lab: Value =
        serde_json::from_str(&text).map_err(|e| LabError(format!("{}: {e}", file.display())))?;
    lab["images"]["python"] = Value::from(image);
    let mut out = serde_json::to_string_pretty(&lab).unwrap_or_default();
    out.push('\n');
    files::write_atomic(&file, out.as_bytes())
        .map_err(|e| LabError(format!("{}: {e}", file.display())))
}

/// Builds started in this process, so each writes its image id to its own file.
static BUILDS: AtomicU64 = AtomicU64::new(0);

/// Builds the lab image with the container tool, which fetches the tools only while building, and pins it by digest.
pub fn build(course: &Course, through: &PackageId, tool: &str) -> Result<String, LabError> {
    let recipe = recipe(course, through)?;
    let tag = format!("localhost/forge-lab:{}", through.as_str().to_lowercase());
    let iid = std::env::temp_dir().join(format!(
        "forge-lab-{}-{}.iid",
        std::process::id(),
        BUILDS.fetch_add(1, Ordering::Relaxed)
    ));
    let iid_arg = iid.to_string_lossy().to_string();
    let mut child = Command::new(tool)
        .args([
            "build",
            "--pull=never",
            "--iidfile",
            &iid_arg,
            "-t",
            &tag,
            "-f",
            "-",
            ".",
        ])
        .current_dir(course.dir())
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| LabError(format!("{tool} build: {e}")))?;
    if let Some(mut input) = child.stdin.take() {
        std::io::Write::write_all(&mut input, recipe.as_bytes())
            .map_err(|e| LabError(format!("{tool} build: {e}")))?;
    }
    let built = child
        .wait()
        .map_err(|e| LabError(format!("{tool} build: {e}")))?;
    let id = std::fs::read_to_string(&iid).unwrap_or_default();
    let _removed = std::fs::remove_file(&iid);
    let id = id.trim();
    if !built.success() || id.is_empty() {
        return Err(LabError(format!("{tool} build failed for {tag}")));
    }
    let inspected = Command::new(tool)
        .args(["image", "inspect", "--format", "{{.Digest}}", id])
        .output()
        .map_err(|e| LabError(format!("{tool} image inspect: {e}")))?;
    let digest = String::from_utf8_lossy(&inspected.stdout)
        .trim()
        .to_string();
    if !inspected.status.success() || !digest.starts_with("sha256:") {
        return Err(LabError(format!("{tool} gave no digest for {tag}")));
    }
    let image = format!("{tag}@{digest}");
    pin(course.dir(), &image)?;
    Ok(image)
}

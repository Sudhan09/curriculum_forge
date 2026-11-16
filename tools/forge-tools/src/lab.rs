//! The course's lab image: its pinned Python image with pytest and the tools of every week so far, built once by hand.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::process::{Command, Stdio};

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

/// A pinned requirement's library name, as pip compares names.
fn library(pin: &str) -> String {
    pin.split("==")
        .next()
        .unwrap_or_default()
        .trim()
        .to_lowercase()
        .replace('_', "-")
}

/// Whether a tool is one library pinned to one version, in characters a shell and pip read as one plain word.
fn pinned(pin: &str) -> bool {
    pin.split_once("==").is_some_and(|(name, version)| {
        let word = |text: &str| {
            !text.is_empty()
                && text
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".+_-".contains(c))
        };
        name.starts_with(|c: char| c.is_ascii_alphanumeric()) && word(name) && word(version)
    })
}

/// The Containerfile: the course's Python image with the test tools and the tools of each week up to `through`.
pub fn recipe(course: &Course, through: &PackageId) -> Result<String, LabError> {
    let base = course
        .lab()
        .images
        .get("python")
        .ok_or_else(|| LabError("the course's lab names no python image".to_string()))?;
    let mut pins: BTreeMap<String, (String, String)> = TEST_TOOLS
        .iter()
        .map(|pin| (library(pin), ((*pin).to_string(), "the lab".to_string())))
        .collect();
    for entry in course.curriculum() {
        let week = PackageId::parse(course, &entry.id).map_err(|e| LabError(e.to_string()))?;
        let tools = course
            .week_plan(&week)
            .and_then(|plan| plan.tools.clone())
            .unwrap_or_default();
        for tool in tools {
            let pin = tool.replace(' ', "");
            if !pinned(&pin) {
                return Err(LabError(format!(
                    "{week}'s tool {tool} isn't pinned to one version, such as {tool}==1.0"
                )));
            }
            match pins.get(&library(&pin)) {
                Some((held, by)) if *held != pin => {
                    return Err(LabError(format!(
                        "{by} pins {held} and {week} pins {pin}; one lab can't hold both"
                    )));
                }
                Some(_) => {}
                None => {
                    pins.insert(library(&pin), (pin, week.to_string()));
                }
            }
        }
        if entry.id == through.as_str() {
            break;
        }
    }
    let listed: Vec<&str> = pins.values().map(|(pin, _)| pin.as_str()).collect();
    Ok(format!(
        "FROM {base}\nENV PIP_DISABLE_PIP_VERSION_CHECK=1\nRUN pip install --no-cache-dir --only-binary=:all: {}\n",
        listed.join(" ")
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

/// Builds the lab image with the container tool, which fetches the tools only while building, and pins it by digest.
pub fn build(course: &Course, through: &PackageId, tool: &str) -> Result<String, LabError> {
    let recipe = recipe(course, through)?;
    let tag = format!("localhost/forge-lab:{}", through.as_str().to_lowercase());
    let iid = std::env::temp_dir().join(format!(
        "forge-lab-{}-{}.iid",
        std::process::id(),
        through.as_str().to_lowercase()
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

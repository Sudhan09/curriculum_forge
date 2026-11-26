//! Reads settings.toml and the environment once at startup, and stops with the name of any bad setting.

use std::collections::BTreeMap;
use std::env;
use std::fmt;
use std::path::{Path, PathBuf};

/// Every setting forge knows; any other name in settings.toml is a mistake.
const KNOWN: [&str; 9] = [
    "FORGE_COURSE_DIR",
    "FORGE_DESK_DIR",
    "FORGE_JOB_MINUTES",
    "FORGE_CONTAINER_TOOL",
    "FORGE_TAILOR_MINUTES",
    "FORGE_TAILOR_DISK_MB",
    "FORGE_PRIVATE_DIR",
    "FORGE_LOG_LEVEL",
    "FORGE_JUDGE_AGENT",
];

/// A bad setting: its name and what is wrong with it.
#[derive(Debug, PartialEq, Eq)]
pub struct SettingError {
    pub name: String,
    pub reason: String,
}

impl fmt::Display for SettingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad setting {}: {}", self.name, self.reason)
    }
}

impl std::error::Error for SettingError {}

/// The checked settings; later code trusts them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub course_dir: Option<PathBuf>,
    pub desk_dir: PathBuf,
    pub job_minutes: u64,
    pub container_tool: String,
    pub tailor_minutes: u64,
    pub tailor_disk_mb: u64,
    pub private_dir: Option<PathBuf>,
    pub log_level: String,
    /// The helper type a window starts for the judging jobs; none keeps the window's own model.
    pub judge_agent: Option<String>,
}

fn bad(name: &str, reason: impl Into<String>) -> SettingError {
    SettingError {
        name: name.to_string(),
        reason: reason.into(),
    }
}

fn home() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

fn expand(text: &str) -> PathBuf {
    match text.strip_prefix("~/") {
        Some(rest) => home().join(rest),
        None => PathBuf::from(text),
    }
}

/// The settings file: XDG_CONFIG_HOME, or ~/.config, then curriculum_forge/settings.toml.
pub fn settings_file() -> PathBuf {
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".config"));
    config.join("curriculum_forge/settings.toml")
}

/// Reads settings.toml's flat form: NAME = "text" or NAME = 123 on each line, with # comments.
fn file_values(path: &Path) -> Result<BTreeMap<String, String>, SettingError> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Ok(BTreeMap::new());
    };
    let mut values = BTreeMap::new();
    for (number, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let where_ = format!("{} line {}", path.display(), number + 1);
        let (name, value) = line
            .split_once('=')
            .ok_or_else(|| bad(&where_, "expected NAME = value"))?;
        let name = name.trim();
        if !KNOWN.contains(&name) {
            return Err(bad(name, "is not a forge setting"));
        }
        let value = value.trim();
        let parsed = if let Some(rest) = value.strip_prefix('"') {
            let (inside, after) = rest
                .split_once('"')
                .ok_or_else(|| bad(name, "has no closing quote"))?;
            let after = after.trim();
            if inside.contains('\\') || !(after.is_empty() || after.starts_with('#')) {
                return Err(bad(name, "must be plain text in quotes"));
            }
            inside.to_string()
        } else {
            let number = value.split('#').next().unwrap_or_default().trim();
            if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
                return Err(bad(name, "must be text in quotes or a whole number"));
            }
            number.to_string()
        };
        values.insert(name.to_string(), parsed);
    }
    Ok(values)
}

fn minutes(
    values: &BTreeMap<String, String>,
    name: &str,
    default: u64,
) -> Result<u64, SettingError> {
    match values.get(name).filter(|v| !v.is_empty()) {
        None => Ok(default),
        Some(text) => match text.parse::<u64>() {
            Ok(n) if n > 0 => Ok(n),
            _ => Err(bad(
                name,
                format!("{text:?} is not a whole number above zero"),
            )),
        },
    }
}

impl Settings {
    /// Reads the settings file, then lets each environment variable of the same name override it.
    pub fn load() -> Result<Settings, SettingError> {
        let mut values = file_values(&settings_file())?;
        for name in KNOWN {
            if let Ok(value) = env::var(name) {
                values.insert(name.to_string(), value);
            }
        }
        Settings::from_values(&values)
    }

    /// Checks each value and fills the defaults.
    pub fn from_values(values: &BTreeMap<String, String>) -> Result<Settings, SettingError> {
        let path = |name: &str| {
            values
                .get(name)
                .filter(|v| !v.is_empty())
                .map(|v| expand(v))
        };
        let container_tool = values
            .get("FORGE_CONTAINER_TOOL")
            .cloned()
            .unwrap_or_else(|| "auto".to_string());
        if !["auto", "podman", "docker"].contains(&container_tool.as_str()) {
            return Err(bad(
                "FORGE_CONTAINER_TOOL",
                format!("{container_tool:?} is not auto, podman or docker"),
            ));
        }
        let log_level = values
            .get("FORGE_LOG_LEVEL")
            .cloned()
            .unwrap_or_else(|| "info".to_string());
        if !["error", "warning", "info", "debug"].contains(&log_level.as_str()) {
            return Err(bad(
                "FORGE_LOG_LEVEL",
                format!("{log_level:?} is not error, warning, info or debug"),
            ));
        }
        let judge_agent = values
            .get("FORGE_JUDGE_AGENT")
            .filter(|name| !name.is_empty())
            .cloned();
        if let Some(name) = &judge_agent
            && !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(bad(
                "FORGE_JUDGE_AGENT",
                format!("{name:?} is not a helper type's name: letters, digits, _ and - only"),
            ));
        }
        Ok(Settings {
            course_dir: path("FORGE_COURSE_DIR"),
            desk_dir: path("FORGE_DESK_DIR")
                .unwrap_or_else(|| home().join(".local/share/curriculum_forge/desk")),
            job_minutes: minutes(values, "FORGE_JOB_MINUTES", 30)?,
            container_tool,
            tailor_minutes: minutes(values, "FORGE_TAILOR_MINUTES", 60)?,
            tailor_disk_mb: minutes(values, "FORGE_TAILOR_DISK_MB", 200)?,
            private_dir: path("FORGE_PRIVATE_DIR"),
            log_level,
            judge_agent,
        })
    }

    /// The course folder a command names, or FORGE_COURSE_DIR when it names none.
    pub fn course_dir(&self, given: Option<&Path>) -> Result<PathBuf, SettingError> {
        given
            .map(Path::to_path_buf)
            .or_else(|| self.course_dir.clone())
            .ok_or_else(|| {
                bad(
                    "FORGE_COURSE_DIR",
                    "is required when a command names no course",
                )
            })
    }
}

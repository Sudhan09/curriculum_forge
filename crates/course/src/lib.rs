//! Loads and checks a course once: profile, week plans, templates, tone rules, visualization map, lab and prior work.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::DeserializeOwned;

/// The schema number every course JSON file carries in round 1.
pub const SCHEMA: u32 = 1;

/// The document kinds of a package, each with its own template.
pub const DOCUMENT_KINDS: [&str; 3] = ["theory", "practical", "answers"];

/// Why a course could not be loaded or a value could not be found in it.
#[derive(Debug)]
pub enum CourseError {
    /// A course file is missing or malformed; names the file and the reason.
    Data { file: PathBuf, reason: String },
    /// An id that isn't in the curriculum.
    UnknownPackage { id: String },
}

impl fmt::Display for CourseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CourseError::Data { file, reason } => {
                write!(f, "Course data error in {}: {reason}", file.display())
            }
            CourseError::UnknownPackage { id } => write!(f, "No package {id} in this course"),
        }
    }
}

impl std::error::Error for CourseError {}

/// Line targets for each document of a package.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct LineTargets {
    pub theory: u32,
    pub practical: u32,
    pub answers: u32,
}

/// course.json: the course's name, whether it is a proof course, and the learner's settings.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CourseSettings {
    pub schema: u32,
    pub name: String,
    pub proof: bool,
    pub study_days: Vec<String>,
    pub line_targets: LineTargets,
}

/// One package in the curriculum, in teaching order.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CurriculumEntry {
    pub id: String,
    pub title: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CurriculumFile {
    schema: u32,
    packages: Vec<CurriculumEntry>,
}

/// One package's compiled plan; round 1's skeleton reads its objective and concepts.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeekPlan {
    pub schema: u32,
    pub id: String,
    pub objective: String,
    pub concepts: Vec<String>,
}

/// The lab: images pinned by digest, limits, and the network rule.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabSetup {
    pub schema: u32,
    pub images: BTreeMap<String, String>,
    pub run_seconds: u32,
    pub test_seconds: u32,
    pub memory_mb: u32,
    pub network: String,
}

/// A package id checked against the curriculum, such as W03.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackageId(String);

impl PackageId {
    /// Checks the text against the course's curriculum.
    pub fn parse(course: &Course, text: &str) -> Result<PackageId, CourseError> {
        if course.curriculum.iter().any(|entry| entry.id == text) {
            Ok(PackageId(text.to_string()))
        } else {
            Err(CourseError::UnknownPackage {
                id: text.to_string(),
            })
        }
    }

    /// The id's text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PackageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A course folder, loaded and checked once; later code trusts it.
#[derive(Clone, Debug)]
pub struct Course {
    dir: PathBuf,
    settings: CourseSettings,
    curriculum: Vec<CurriculumEntry>,
    plans: BTreeMap<String, WeekPlan>,
    templates: BTreeMap<String, String>,
    tone: String,
    lab: LabSetup,
}

fn data_error(file: &Path, reason: impl Into<String>) -> CourseError {
    CourseError::Data {
        file: file.to_path_buf(),
        reason: reason.into(),
    }
}

fn read_text(file: &Path) -> Result<String, CourseError> {
    fs::read_to_string(file).map_err(|e: io::Error| data_error(file, e.to_string()))
}

fn read_json<T: DeserializeOwned>(file: &Path) -> Result<T, CourseError> {
    serde_json::from_str(&read_text(file)?).map_err(|e| data_error(file, e.to_string()))
}

fn check_schema(file: &Path, schema: u32) -> Result<(), CourseError> {
    if schema == SCHEMA {
        Ok(())
    } else {
        Err(data_error(
            file,
            format!("schema {schema} is not the supported schema {SCHEMA}"),
        ))
    }
}

fn is_pinned(image: &str) -> bool {
    image.split_once("@sha256:").is_some_and(|(name, digest)| {
        !name.is_empty()
            && digest.len() == 64
            && digest
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    })
}

const WEEKDAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];

impl Course {
    /// Loads and checks every part of a course folder; a bad file stops the load.
    pub fn open(dir: &Path) -> Result<Course, CourseError> {
        let settings_file = dir.join("course.json");
        let settings: CourseSettings = read_json(&settings_file)?;
        check_schema(&settings_file, settings.schema)?;
        if settings.name.trim().is_empty() {
            return Err(data_error(&settings_file, "the course has no name"));
        }
        if let Some(day) = settings
            .study_days
            .iter()
            .find(|d| !WEEKDAYS.contains(&d.as_str()))
        {
            return Err(data_error(
                &settings_file,
                format!("{day} is not a weekday (mon to sun)"),
            ));
        }
        let targets = &settings.line_targets;
        if targets.theory == 0 || targets.practical == 0 || targets.answers == 0 {
            return Err(data_error(
                &settings_file,
                "every line target must be above zero",
            ));
        }

        let curriculum_file = dir.join("design/curriculum/curriculum.json");
        let curriculum: CurriculumFile = read_json(&curriculum_file)?;
        check_schema(&curriculum_file, curriculum.schema)?;
        if curriculum.packages.is_empty() {
            return Err(data_error(
                &curriculum_file,
                "the curriculum lists no package",
            ));
        }
        let mut plans = BTreeMap::new();
        for entry in &curriculum.packages {
            let plan_file = dir.join(format!("design/curriculum/{}.json", entry.id));
            let plan: WeekPlan = read_json(&plan_file)?;
            check_schema(&plan_file, plan.schema)?;
            if plan.id != entry.id {
                return Err(data_error(
                    &plan_file,
                    format!("the plan's id {} differs from {}", plan.id, entry.id),
                ));
            }
            if plans.insert(entry.id.clone(), plan).is_some() {
                return Err(data_error(
                    &curriculum_file,
                    format!("{} is listed twice", entry.id),
                ));
            }
        }

        let mut templates = BTreeMap::new();
        for kind in DOCUMENT_KINDS {
            let file = dir.join(format!("design/templates/{kind}.md"));
            let text = read_text(&file)?;
            if text.trim().is_empty() {
                return Err(data_error(&file, "the template is empty"));
            }
            templates.insert(kind.to_string(), text);
        }

        let tone_file = dir.join("design/tone/rules.md");
        let tone = read_text(&tone_file)?;
        if tone.trim().is_empty() {
            return Err(data_error(&tone_file, "the tone rules are empty"));
        }

        let lab_file = dir.join("design/labs/lab.json");
        let lab: LabSetup = read_json(&lab_file)?;
        check_schema(&lab_file, lab.schema)?;
        if lab.images.is_empty() {
            return Err(data_error(&lab_file, "the lab names no image"));
        }
        if let Some((name, image)) = lab.images.iter().find(|(_, image)| !is_pinned(image)) {
            return Err(data_error(
                &lab_file,
                format!("image {name} ({image}) is not pinned by a sha256 digest"),
            ));
        }
        if lab.network != "none" {
            return Err(data_error(
                &lab_file,
                format!(
                    "network {} is not allowed; lessons run with none",
                    lab.network
                ),
            ));
        }
        if lab.run_seconds == 0 || lab.test_seconds == 0 || lab.memory_mb == 0 {
            return Err(data_error(&lab_file, "every lab limit must be above zero"));
        }

        Ok(Course {
            dir: dir.to_path_buf(),
            settings,
            curriculum: curriculum.packages,
            plans,
            templates,
            tone,
            lab,
        })
    }

    /// The course folder.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// course.json's settings and profile.
    pub fn settings(&self) -> &CourseSettings {
        &self.settings
    }

    /// The packages in teaching order.
    pub fn curriculum(&self) -> &[CurriculumEntry] {
        &self.curriculum
    }

    /// A package's plan; every curriculum entry has one, checked at load.
    pub fn week_plan(&self, id: &PackageId) -> Option<&WeekPlan> {
        self.plans.get(id.as_str())
    }

    /// The template for one document kind (theory, practical or answers).
    pub fn template(&self, kind: &str) -> Option<&str> {
        self.templates.get(kind).map(String::as_str)
    }

    /// The tone rules every writer follows.
    pub fn tone(&self) -> &str {
        &self.tone
    }

    /// The lab's images, limits and network rule.
    pub fn lab(&self) -> &LabSetup {
        &self.lab
    }
}

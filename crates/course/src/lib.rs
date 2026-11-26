//! Loads and checks a course once: profile, week plans, templates, tone rules, visualization map, lab and prior work.

mod prior;
mod store;

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use prior::{PriorWeek, PriorWork, TaughtTerm};

/// The schema number every course JSON file carries in round 1.
pub const SCHEMA: u32 = 1;

/// The document kinds of a package, each with its own template.
pub const DOCUMENT_KINDS: [&str; 3] = ["theory", "practical", "answers"];

/// The approved templates: Theory, the Practical's Round 1, Build & Ship for its other rounds, and the Answers.
pub const TEMPLATES: [&str; 4] = ["theory", "practical", "build-ship", "answers"];

/// The flow map, which sits on every Practical part and is never listed in the map.
pub const FLOW_MAP: &str = "P26";

/// The most words a sentence has (goal 13).
pub const SENTENCE_WORDS: u32 = 20;
/// The most words a Theory concept has; there is no minimum (owner, 2026-11-16).
pub const CONCEPT_WORDS: u32 = 500;
/// The most words a Practical paragraph has.
pub const PARAGRAPH_WORDS: u32 = 100;
/// The fewest and most words a Round 1 part's opening has, as the approved template sets.
pub const OPENING_WORDS: (u32, u32) = (50, 70);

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

/// The learner's computer, which the Coach tailors to and the lab must fit.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Computer {
    pub os: String,
    pub cpu_cores: u32,
    pub memory_gb: u32,
    pub gpu: Option<String>,
}

/// The learner's profile: their computer and the hours a week they study.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub computer: Computer,
    pub hours_per_week: u32,
}

/// course.json: the course's name, whether it is a proof course, the learner's profile and settings.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CourseSettings {
    pub schema: u32,
    pub name: String,
    pub proof: bool,
    pub profile: Profile,
    pub study_days: Vec<String>,
    pub line_targets: LineTargets,
}

/// One tone lint rule: words, phrases or a pattern no writer may use, and what to do instead.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ToneRule {
    pub id: String,
    pub kind: String,
    pub patterns: Vec<String>,
    pub message: String,
}

impl ToneRule {
    /// The rule's patterns as compiled: words and phrases match whole words in any case, a regex as written.
    pub fn regexes(&self) -> Result<Vec<regex::Regex>, String> {
        self.patterns
            .iter()
            .map(|p| {
                let text = if self.kind == "regex" {
                    p.clone()
                } else {
                    format!(r"(?i)\b(?:{p})\b")
                };
                regex::Regex::new(&text).map_err(|_| p.clone())
            })
            .collect()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToneLint {
    schema: u32,
    rules: Vec<ToneRule>,
}

/// One topic's pictures: the Theory's main type and at most one helper, and the Practical's learner-fed types.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TopicPictures {
    pub package: String,
    pub topic: String,
    pub theory: Vec<String>,
    pub practical: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VisualizationMap {
    schema: u32,
    topics: Vec<TopicPictures>,
}

/// A lab service lessons may call, such as Postgres: its pinned image and a network that never reaches the internet.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct LabService {
    pub image: String,
    pub network: String,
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

/// A learner-facing string, with the source wording when the learner form differs.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace: Option<String>,
}

/// A document's word band: its name and the fewest and most words.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Band {
    pub name: String,
    pub min: u32,
    pub max: u32,
}

/// One entry of a plan's bands: a whole band, or a single word limit such as theory_max.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum BandEntry {
    Band(Band),
    Words(u32),
}

/// One study day of the week, with how its work is verified.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PlanDay {
    pub day: String,
    pub weekday: String,
    pub shape: Option<String>,
    pub verify: String,
    pub title: Text,
}

/// One concept the week covers, on its day, as taught, recalled, replayed or for awareness only.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Concept {
    pub day: String,
    pub status: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace: Option<String>,
}

/// A contract a package hands on: the package, the weeks it was built in, and its public face.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub package: String,
    pub built_in: String,
    pub contract: String,
}

/// One package's compiled plan from the repo engine, read as it wrote it; the import adds the schema.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WeekPlan {
    pub schema: u32,
    pub id: String,
    pub kind: String,
    pub program: String,
    pub calendar: u32,
    pub chunk: String,
    pub objective: Text,
    pub chains_into: Text,
    pub bands: BTreeMap<String, BandEntry>,
    pub tools: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toolbox: Option<Vec<Value>>,
    pub days: Vec<PlanDay>,
    pub concepts: Vec<Concept>,
    pub builds: Vec<Value>,
    pub notes: Vec<Value>,
    pub bugs: Vec<Value>,
    pub defense_questions: Vec<Value>,
    pub measured: Vec<Value>,
    pub reps: Vec<Value>,
    pub weekend: Vec<Value>,
    pub ship: Vec<Value>,
    pub threads: Vec<Value>,
    pub ordering: Vec<Value>,
    pub checkpoint: Value,
    pub interview: Value,
    pub continuity: Option<Value>,
    pub contracts: Vec<Contract>,
    pub contracts_called: Vec<String>,
}

/// Plan kinds the repo engine compiles.
const PLAN_KINDS: [&str; 3] = ["normal", "capstone", "program"];
/// How a plan may cover a concept.
const CONCEPT_STATUSES: [&str; 4] = ["taught", "recall", "awareness", "replay"];

impl WeekPlan {
    /// Why the plan can't be used, if it can't: checked once at load.
    fn problem(&self) -> Option<String> {
        if !PLAN_KINDS.contains(&self.kind.as_str()) {
            return Some(format!(
                "kind {} is not normal, capstone or program",
                self.kind
            ));
        }
        if self.objective.text.trim().is_empty() {
            return Some("the plan has no objective".to_string());
        }
        if self.days.is_empty() {
            return Some("the plan has no day".to_string());
        }
        let mut days = std::collections::BTreeSet::new();
        if let Some(twice) = self.days.iter().find(|d| !days.insert(d.day.as_str())) {
            return Some(format!("day {} is listed twice", twice.day));
        }
        if self.concepts.is_empty() {
            return Some("the plan has no concept".to_string());
        }
        for concept in &self.concepts {
            if !CONCEPT_STATUSES.contains(&concept.status.as_str()) {
                return Some(format!("concept status {} is unknown", concept.status));
            }
            if !days.contains(concept.day.as_str()) {
                return Some(format!(
                    "a concept is on day {}, which the plan lacks",
                    concept.day
                ));
            }
        }
        if let Some(problem) = self.lists_problem(&days) {
            return Some(problem);
        }
        if self.bands.is_empty() {
            return Some("the plan has no word band".to_string());
        }
        for (name, entry) in &self.bands {
            if let BandEntry::Band(band) = entry
                && !(0 < band.min && band.min <= band.max)
            {
                return Some(format!("band {name} needs 0 < min <= max"));
            }
        }
        None
    }
}

impl WeekPlan {
    /// Why the plan's lists or objects have the wrong shape: lists hold objects, and a dated entry names a plan day.
    fn lists_problem(&self, days: &std::collections::BTreeSet<&str>) -> Option<String> {
        let dated = [
            ("builds", &self.builds),
            ("bugs", &self.bugs),
            ("defense_questions", &self.defense_questions),
            ("measured", &self.measured),
            ("notes", &self.notes),
            ("reps", &self.reps),
            ("weekend", &self.weekend),
        ];
        let undated = [
            ("ship", &self.ship),
            ("threads", &self.threads),
            ("ordering", &self.ordering),
            ("toolbox", self.toolbox.as_ref().unwrap_or(&self.weekend)),
        ];
        for (name, items, needs_day) in dated
            .iter()
            .map(|(n, i)| (n, i, true))
            .chain(undated.iter().map(|(n, i)| (n, i, false)))
        {
            for item in items.iter() {
                let Some(fields) = item.as_object() else {
                    return Some(format!("{name} holds a value that isn't an object"));
                };
                match (needs_day, fields.get("day").and_then(Value::as_str)) {
                    (false, _) => {}
                    (true, None) => return Some(format!("an entry of {name} has no day")),
                    (true, Some(day)) if !days.contains(day) => {
                        return Some(format!(
                            "an entry of {name} is on day {day}, which the plan lacks"
                        ));
                    }
                    (true, Some(_)) => {}
                }
            }
        }
        for (name, value) in [
            ("checkpoint", &self.checkpoint),
            ("interview", &self.interview),
        ] {
            if !value.is_object() {
                return Some(format!("{name} must be an object"));
            }
        }
        if self.continuity.as_ref().is_some_and(|c| !c.is_object()) {
            return Some("continuity must be an object or null".to_string());
        }
        None
    }
}

/// Whether a package id is safe as a file name: letters, digits and dashes, starting with a letter or digit.
pub fn is_safe_id(id: &str) -> bool {
    id.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && id.len() <= 32
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// The lab: images pinned by digest, limits, and the network rule.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabSetup {
    pub schema: u32,
    pub images: BTreeMap<String, String>,
    pub services: BTreeMap<String, LabService>,
    pub devices: Vec<String>,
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
    tone_lint: Vec<ToneRule>,
    pictures: Vec<TopicPictures>,
    lab: LabSetup,
}

pub(crate) fn data_error(file: &Path, reason: impl Into<String>) -> CourseError {
    CourseError::Data {
        file: file.to_path_buf(),
        reason: reason.into(),
    }
}

fn read_json<T: DeserializeOwned>(file: &Path) -> Result<T, CourseError> {
    serde_json::from_str(&store::read_text(file)?).map_err(|e| data_error(file, e.to_string()))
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
const SYSTEMS: [&str; 3] = ["linux", "macos", "windows"];
const TONE_KINDS: [&str; 3] = ["words", "phrases", "regex"];
const SERVICE_NETWORKS: [&str; 2] = ["none", "internal"];

/// Whether a name is one of the visualization types, P01 to P26.
fn is_picture_type(name: &str) -> bool {
    name.strip_prefix('P')
        .filter(|n| n.len() == 2)
        .and_then(|n| n.parse::<u32>().ok())
        .is_some_and(|n| (1..=26).contains(&n))
}

/// Why the profile can't be used, if it can't.
fn profile_problem(profile: &Profile) -> Option<String> {
    let computer = &profile.computer;
    if !SYSTEMS.contains(&computer.os.as_str()) {
        return Some(format!("os {} is not linux, macos or windows", computer.os));
    }
    if computer.cpu_cores == 0 || computer.memory_gb == 0 {
        return Some("the computer needs at least one core and 1 GB of memory".to_string());
    }
    if !(1..=168).contains(&profile.hours_per_week) {
        return Some("hours_per_week must be 1 to 168".to_string());
    }
    None
}

/// Why the tone lint can't be used, if it can't.
fn tone_problem(rules: &[ToneRule]) -> Option<String> {
    let mut ids = std::collections::BTreeSet::new();
    for rule in rules {
        if !ids.insert(rule.id.as_str()) {
            return Some(format!("rule {} is listed twice", rule.id));
        }
        if !TONE_KINDS.contains(&rule.kind.as_str()) {
            return Some(format!(
                "rule {} has kind {}, not words, phrases or regex",
                rule.id, rule.kind
            ));
        }
        if rule.patterns.is_empty() || rule.patterns.iter().any(|p| p.trim().is_empty()) {
            return Some(format!("rule {} needs patterns, none empty", rule.id));
        }
        if rule.message.trim().is_empty() {
            return Some(format!("rule {} has no message", rule.id));
        }
        if let Err(pattern) = rule.regexes() {
            return Some(format!(
                "rule {} has a pattern that doesn't compile: {pattern}",
                rule.id
            ));
        }
    }
    None
}

/// Why a topic's pictures break the map's rules, if they do.
fn pictures_problem(topic: &TopicPictures, plans: &BTreeMap<String, WeekPlan>) -> Option<String> {
    let name = &topic.topic;
    if !plans.contains_key(&topic.package) {
        return Some(format!(
            "{name}: package {} is not in the curriculum",
            topic.package
        ));
    }
    if topic.topic.trim().is_empty() {
        return Some(format!("a topic of {} has no name", topic.package));
    }
    if !(1..=2).contains(&topic.theory.len()) {
        return Some(format!(
            "{name}: the Theory needs a main type and at most one helper"
        ));
    }
    let all = topic.theory.iter().chain(&topic.practical);
    if let Some(bad) = all.clone().find(|t| !is_picture_type(t)) {
        return Some(format!("{name}: {bad} is not a type from P01 to P26"));
    }
    if topic.practical.iter().any(|t| t == FLOW_MAP) {
        return Some(format!(
            "{name}: {FLOW_MAP} sits on every Practical part, so it is never listed"
        ));
    }
    None
}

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
        if let Some(problem) = profile_problem(&settings.profile) {
            return Err(data_error(&settings_file, problem));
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
            if !is_safe_id(&entry.id) {
                return Err(data_error(
                    &curriculum_file,
                    format!(
                        "package id {} may hold only letters, digits and dashes",
                        entry.id
                    ),
                ));
            }
            let plan_file = dir.join(format!("design/curriculum/{}.json", entry.id));
            let plan: WeekPlan = read_json(&plan_file)?;
            check_schema(&plan_file, plan.schema)?;
            if plan.id != entry.id {
                return Err(data_error(
                    &plan_file,
                    format!("the plan's id {} differs from {}", plan.id, entry.id),
                ));
            }
            if let Some(problem) = plan.problem() {
                return Err(data_error(&plan_file, problem));
            }
            if plans.insert(entry.id.clone(), plan).is_some() {
                return Err(data_error(
                    &curriculum_file,
                    format!("{} is listed twice", entry.id),
                ));
            }
        }

        let ids: Vec<String> = curriculum.packages.iter().map(|e| e.id.clone()).collect();
        prior::check(dir, &ids)?;

        let mut templates = BTreeMap::new();
        for kind in TEMPLATES {
            let file = dir.join(format!("design/templates/{kind}.md"));
            let text = store::read_text(&file)?;
            if text.trim().is_empty() {
                return Err(data_error(&file, "the template is empty"));
            }
            if !text.trim_start().starts_with("# ") {
                return Err(data_error(
                    &file,
                    "the template must start with its # title",
                ));
            }
            templates.insert(kind.to_string(), text);
        }

        let tone_file = dir.join("design/tone/rules.md");
        let tone = store::read_text(&tone_file)?;
        if tone.trim().is_empty() {
            return Err(data_error(&tone_file, "the tone rules are empty"));
        }
        let lint_file = dir.join("design/tone/lint.json");
        let lint: ToneLint = read_json(&lint_file)?;
        check_schema(&lint_file, lint.schema)?;
        if let Some(problem) = tone_problem(&lint.rules) {
            return Err(data_error(&lint_file, problem));
        }

        let map_file = dir.join("design/visualizations/map.json");
        let map: VisualizationMap = read_json(&map_file)?;
        check_schema(&map_file, map.schema)?;
        if let Some(problem) = map.topics.iter().find_map(|t| pictures_problem(t, &plans)) {
            return Err(data_error(&map_file, problem));
        }

        let lab_file = dir.join("design/labs/lab.json");
        let lab: LabSetup = read_json(&lab_file)?;
        check_schema(&lab_file, lab.schema)?;
        if lab.images.is_empty() {
            return Err(data_error(&lab_file, "the lab names no image"));
        }
        if let Some((name, image)) = lab
            .images
            .iter()
            .chain(lab.services.iter().map(|(name, s)| (name, &s.image)))
            .find(|(_, image)| !is_pinned(image))
        {
            return Err(data_error(
                &lab_file,
                format!("image {name} ({image}) is not pinned by a sha256 digest"),
            ));
        }
        if let Some((name, service)) = lab
            .services
            .iter()
            .find(|(_, s)| !SERVICE_NETWORKS.contains(&s.network.as_str()))
        {
            return Err(data_error(
                &lab_file,
                format!(
                    "service {name} has network {}; a service never reaches the internet (none or internal)",
                    service.network
                ),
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
            tone_lint: lint.rules,
            pictures: map.topics,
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

    /// The tone lint's rules, which the banned-content check applies.
    pub fn tone_lint(&self) -> &[ToneRule] {
        &self.tone_lint
    }

    /// A package's topics and their pictures; every Practical part also gets the flow map, P26.
    pub fn pictures(&self, id: &PackageId) -> Vec<&TopicPictures> {
        self.pictures
            .iter()
            .filter(|t| t.package == id.as_str())
            .collect()
    }

    /// The template for one kind: theory, practical (Round 1), build-ship or answers.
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

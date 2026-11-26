//! Merge, repair, close and second review: how findings become conditions and how each step moves them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::conditions::{Actor, Condition, ConditionStatus, Finding, FindingId};
use crate::{Package, SCHEMA};

/// One condition the repair session says it fixed, with its evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepairMark {
    pub number: u32,
    pub evidence: String,
    /// The repair asks the Reviewer to withdraw it, since no change inside the package can meet it.
    pub withdraw: bool,
}

/// What one repair session handed in: changed files and the conditions it self-verified.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Repair {
    pub files: BTreeMap<String, Vec<u8>>,
    pub marks: Vec<RepairMark>,
}

/// The Reviewer's word on one condition at closure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Fixed,
    StillOpen,
    Withdraw,
}

/// One closure verdict with the line that shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewVerdict {
    pub number: u32,
    pub verdict: Verdict,
    pub evidence: String,
}

/// What one closure handed in: every check's fresh report, the Reviewer's verdicts and any regression it found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Closure {
    pub reports: BTreeMap<String, Vec<u8>>,
    pub verdicts: Vec<ReviewVerdict>,
    pub findings: Vec<String>,
    /// replay/report.json as the checks saw it; empty keeps the stored one.
    pub report: Vec<u8>,
    /// The closing Reviewer's job id, which the next closure continues; empty when no Reviewer ran.
    pub reviewer: String,
}

/// One code or draft file the repairs changed since the last closure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub before: Option<Vec<u8>>,
    pub after: Option<Vec<u8>>,
}

/// Where the closure base keeps a copy of every judged file, as it stood at the last merge or closure.
const BASE: &str = "closure/base/";

/// A second fresh Reviewer's answer to one proposed withdrawal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecondOpinion {
    pub number: u32,
    pub agrees: bool,
    pub evidence: String,
}

/// conditions.json: every condition frozen for this version, in number order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConditionsFile {
    pub schema: u32,
    pub conditions: Vec<Condition>,
}

/// A stored check report, read loosely: package keeps reports but never depends on checks.
#[derive(Clone, Debug, Default, Deserialize)]
struct StoredReport {
    #[serde(default)]
    implementation_hash: String,
    #[serde(default)]
    rule_data_hash: String,
    #[serde(default)]
    mode: String,
    #[serde(default)]
    passed: bool,
    #[serde(default)]
    judged: BTreeMap<String, String>,
    #[serde(default)]
    findings: Vec<StoredFinding>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct StoredFinding {
    #[serde(default)]
    document: String,
    #[serde(default)]
    section: String,
    #[serde(default)]
    what: String,
    #[serde(default)]
    fix: String,
}

/// An unreadable report counts as a failed judging one, so it can never let a package through.
fn parse_report(bytes: &[u8]) -> StoredReport {
    serde_json::from_slice(bytes).unwrap_or_else(|_| StoredReport {
        mode: "judging".to_string(),
        passed: false,
        judged: BTreeMap::new(),
        findings: vec![StoredFinding {
            document: String::new(),
            section: String::new(),
            what: "the check's report is unreadable".to_string(),
            fix: "run the check again".to_string(),
        }],
        ..StoredReport::default()
    })
}

impl StoredReport {
    fn judging(&self) -> bool {
        self.mode == "judging"
    }

    fn findings_of(&self, check: &str) -> Vec<Finding> {
        self.findings
            .iter()
            .map(|f| {
                let mut finding =
                    Finding::new(check, &f.document, &f.section, check, &f.what, &f.fix);
                finding.judged = self.judged.clone();
                finding
            })
            .collect()
    }
}

/// The files every check and the Reviewer judge: the code, the drafts and the replay report.
fn judged_files(index: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    index
        .iter()
        .filter(|(path, _)| {
            path.starts_with("code/") || path.starts_with("drafts/") || *path == crate::REPORT
        })
        .map(|(path, hash)| (path.clone(), hash.clone()))
        .collect()
}

/// A Reviewer finding from its JSON text; text that isn't an object becomes the finding's description.
fn reviewer_finding(text: &str, judged: &BTreeMap<String, String>) -> Finding {
    let value: Value = serde_json::from_str(text).unwrap_or(Value::String(text.to_string()));
    let field = |name: &str| value.get(name).and_then(Value::as_str).unwrap_or_default();
    let what = match &value {
        Value::String(s) => s.clone(),
        _ if field("what").is_empty() => text.to_string(),
        _ => field("what").to_string(),
    };
    let mut finding = Finding::new(
        "reviewer",
        field("document"),
        field("section"),
        field("rule"),
        &what,
        field("fix"),
    );
    finding.evidence = field("evidence").to_string();
    finding.judged = judged.clone();
    finding
}

/// The source of a condition the dependency map raises: a document made from older code or runs.
pub const DEPENDENCY: &str = "dependency";

/// The lines a change added or removed, by an exact ordered diff that keeps repeats, moves and spacing.
fn changed_lines(before: &str, after: &str) -> Vec<String> {
    let (old, new): (Vec<&str>, Vec<&str>) = (before.lines().collect(), after.lines().collect());
    let head = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let tail = old[head..]
        .iter()
        .rev()
        .zip(new[head..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let (old, new) = (&old[head..old.len() - tail], &new[head..new.len() - tail]);
    let mut ids = BTreeMap::new();
    let (a, b) = (number(old, &mut ids), number(new, &mut ids));
    let mut unmatched = (Vec::new(), Vec::new());
    split_diff(&a, &b, (0, 0), &mut unmatched);
    let (removed, added) = unmatched;
    removed
        .iter()
        .map(|i| old[*i])
        .chain(added.iter().map(|j| new[*j]))
        .map(str::to_string)
        .collect()
}

/// Each line as a small number, the same for equal lines, so the diff compares numbers.
fn number<'t>(lines: &[&'t str], ids: &mut BTreeMap<&'t str, usize>) -> Vec<usize> {
    lines
        .iter()
        .map(|line| {
            let next = ids.len();
            *ids.entry(*line).or_insert(next)
        })
        .collect()
}

/// Hirschberg's diff: collects the lines of a and b outside one longest common run, in linear memory.
fn split_diff(a: &[usize], b: &[usize], at: (usize, usize), out: &mut (Vec<usize>, Vec<usize>)) {
    match (a, b) {
        ([], _) => out.1.extend(at.1..at.1 + b.len()),
        (_, []) => out.0.extend(at.0..at.0 + a.len()),
        ([line], _) => match b.iter().position(|x| x == line) {
            Some(k) => out
                .1
                .extend((at.1..at.1 + b.len()).filter(|j| *j != at.1 + k)),
            None => {
                out.0.push(at.0);
                out.1.extend(at.1..at.1 + b.len());
            }
        },
        _ => {
            let mid = a.len() / 2;
            let front = common_row(a[..mid].iter(), b.iter(), b.len());
            let back = common_row(a[mid..].iter().rev(), b.iter().rev(), b.len());
            let split = (0..=b.len())
                .max_by_key(|k| front[*k] + back[b.len() - k])
                .unwrap_or(0);
            split_diff(&a[..mid], &b[..split], at, out);
            split_diff(&a[mid..], &b[split..], (at.0 + mid, at.1 + split), out);
        }
    }
}

/// The longest common run of all of a against each prefix of b.
fn common_row<'l>(
    a: impl Iterator<Item = &'l usize>,
    b: impl Iterator<Item = &'l usize> + Clone,
    width: usize,
) -> Vec<usize> {
    let mut row = vec![0; width + 1];
    for x in a {
        let mut diagonal = 0;
        for (j, y) in b.clone().enumerate() {
            let up = row[j + 1];
            row[j + 1] = if x == y { diagonal + 1 } else { up.max(row[j]) };
            diagonal = up;
        }
    }
    row
}

/// Whether a finding's evidence quotes a line the change added, altered or removed.
fn quotes_a_change(change: &Change, evidence: &str) -> bool {
    let text = |bytes: &Option<Vec<u8>>| {
        bytes
            .as_ref()
            .map(|b| String::from_utf8_lossy(b).into_owned())
            .unwrap_or_default()
    };
    let changed = changed_lines(&text(&change.before), &text(&change.after));
    evidence
        .lines()
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .any(|e| changed.iter().any(|line| line.contains(e)))
}

/// The draft or code file a finding's document names.
fn document_file(document: &str) -> String {
    if document.contains('/') {
        document.to_string()
    } else {
        format!("drafts/{document}.md")
    }
}

/// Adds a finding as the next numbered condition unless a blocking condition already holds its id.
fn freeze(conditions: &mut Vec<Condition>, finding: Finding) {
    let held = |id: &FindingId| conditions.iter().any(|c| c.blocks() && c.finding.id == *id);
    if held(&finding.id) {
        return;
    }
    let number = conditions.iter().map(|c| c.number).max().unwrap_or(0) + 1;
    conditions.push(Condition::open(number, finding));
}

/// A chart move the step's own rules already allow; one that isn't allowed is skipped, never forced.
fn step(condition: &mut Condition, to: ConditionStatus, by: Actor, evidence: &str) {
    let _allowed = condition.move_to(to, by, evidence);
}

impl Package {
    /// The frozen conditions; none before Merge.
    pub fn conditions(&self) -> Vec<Condition> {
        self.read("conditions.json")
            .and_then(|b| serde_json::from_slice::<ConditionsFile>(&b).ok())
            .map(|f| f.conditions)
            .unwrap_or_default()
    }

    /// A copy of every judged file under the closure base, so the next closure judges only what changes after now.
    pub(crate) fn base_writes(&self) -> BTreeMap<String, Vec<u8>> {
        judged_files(&self.state.index)
            .keys()
            .filter_map(|path| Some((format!("{BASE}{path}"), self.read(path)?)))
            .collect()
    }

    /// The code and drafts changed since the last merge or closure: the only text a closure may judge.
    pub fn closure_diff(&self) -> Vec<Change> {
        let now = judged_files(&self.state.index);
        let base: BTreeMap<String, String> = self
            .state
            .index
            .iter()
            .filter_map(|(p, h)| Some((p.strip_prefix(BASE)?.to_string(), h.clone())))
            .collect();
        let paths: std::collections::BTreeSet<&String> = now.keys().chain(base.keys()).collect();
        let changed: Vec<&String> = paths
            .into_iter()
            .filter(|path| now.get(*path) != base.get(*path))
            .collect();
        // A replay report remade from the same code and drafts that differs only in timings has nothing to judge.
        if changed.iter().all(|path| *path == crate::REPORT)
            && steady(self.read(&format!("{BASE}{}", crate::REPORT)))
                == steady(self.read(crate::REPORT))
        {
            return Vec::new();
        }
        changed
            .into_iter()
            .map(|path| Change {
                path: path.clone(),
                before: self.read(&format!("{BASE}{path}")),
                after: self.read(path),
            })
            .collect()
    }

    /// Every stored check report by check name, with the given fresh reports in place of the stored ones.
    fn reports(&self, fresh: &BTreeMap<String, Vec<u8>>) -> BTreeMap<String, StoredReport> {
        let mut reports: BTreeMap<String, StoredReport> = self
            .state
            .index
            .keys()
            .filter_map(|path| {
                let name = path.strip_prefix("checks/")?.strip_suffix(".json")?;
                Some((name.to_string(), parse_report(&self.read(path)?)))
            })
            .collect();
        for (name, bytes) in fresh {
            reports.insert(name.clone(), parse_report(bytes));
        }
        reports
    }

    /// Whether a stored report still counts: the same files and evidence, and the check's current code, rule data and mode.
    fn counts(&self, name: &str, report: &StoredReport) -> bool {
        let current = self.check_versions.as_ref().is_none_or(|versions| {
            versions.get(name).is_some_and(|v| {
                v.implementation_hash == report.implementation_hash
                    && v.rule_data_hash == report.rule_data_hash
                    && v.mode == report.mode
            })
        });
        let mut expected = judged_files(&self.state.index);
        let outside: Vec<&String> = report
            .judged
            .keys()
            .filter(|k| !expected.contains_key(*k))
            .collect();
        for key in outside {
            if let Some(hash) = self.evidence.as_ref().and_then(|e| e.get(key)) {
                expected.insert(key.clone(), hash.clone());
            }
        }
        current && report.judged == expected
    }

    /// The checks' current versions: the ones the engine handed in, or else those the stored reports were made with.
    pub(crate) fn current_checks(&self) -> BTreeMap<String, crate::stale::CheckVersion> {
        if let Some(versions) = &self.check_versions {
            return versions.clone();
        }
        self.reports(&BTreeMap::new())
            .into_iter()
            .map(|(name, r)| {
                let version = crate::stale::CheckVersion {
                    implementation_hash: r.implementation_hash,
                    rule_data_hash: r.rule_data_hash,
                    mode: r.mode,
                };
                (name, version)
            })
            .collect()
    }

    /// The checks whose reports no longer count, and the current checks that have none.
    pub(crate) fn stale_checks(&self) -> Vec<String> {
        let reports = self.reports(&BTreeMap::new());
        let mut stale: Vec<String> = reports
            .iter()
            .filter(|(name, report)| !self.counts(name, report))
            .map(|(name, _)| name.clone())
            .collect();
        if let Some(versions) = &self.check_versions {
            stale.extend(
                versions
                    .keys()
                    .filter(|n| !reports.contains_key(*n))
                    .cloned(),
            );
        }
        stale.sort();
        stale
    }

    /// Whether every current check's report counts for exactly this version, and every judging one passed.
    pub fn checks_pass_now(&self) -> bool {
        let reports = self.reports(&BTreeMap::new());
        let current = |name: &String| {
            self.check_versions
                .as_ref()
                .is_none_or(|versions| versions.contains_key(name))
        };
        let missing = self
            .check_versions
            .as_ref()
            .is_some_and(|versions| versions.keys().any(|n| !reports.contains_key(n)));
        !missing
            && reports
                .iter()
                .filter(|(name, _)| current(name))
                .all(|(name, r)| self.counts(name, r) && (r.passed || !r.judging()))
    }

    /// One finding per document made from older code or runs, so a repair refreshes what it shows.
    fn dependency_findings(&self) -> Vec<Finding> {
        let judged = judged_files(&self.state.index);
        self.stale()
            .documents
            .into_iter()
            .map(|kind| {
                let mut finding = Finding::new(
                    DEPENDENCY,
                    kind,
                    "",
                    "made-from",
                    &format!("the {kind} document was written before what it shows last changed: the code, its runs or the document it follows"),
                    "update every code block and output it shows from the current code and runs, and hand it in",
                );
                finding.judged = judged.clone();
                finding
            })
            .collect()
    }

    /// Freezes every failed judging check, every stale document and every Reviewer finding as a numbered condition.
    pub(crate) fn merged(&self) -> ConditionsFile {
        let mut conditions = Vec::new();
        for finding in self.dependency_findings() {
            freeze(&mut conditions, finding);
        }
        for (name, report) in self.reports(&BTreeMap::new()) {
            if report.judging() && !report.passed {
                for finding in report.findings_of(&name) {
                    freeze(&mut conditions, finding);
                }
            }
        }
        let judged = judged_files(&self.state.index);
        let findings = self
            .read("review/findings.json")
            .and_then(|b| serde_json::from_slice::<crate::ReviewFindings>(&b).ok())
            .map(|r| r.findings)
            .unwrap_or_default();
        for text in findings {
            freeze(&mut conditions, reviewer_finding(&text, &judged));
        }
        ConditionsFile {
            schema: SCHEMA,
            conditions,
        }
    }

    /// The repair's changed code and drafts, and its marks moved Open to Edited to Self-verified.
    pub(crate) fn repaired(&self, repair: Repair) -> (BTreeMap<String, Vec<u8>>, ConditionsFile) {
        let handed: Vec<String> = repair
            .files
            .keys()
            .filter(|path| path.starts_with("drafts/"))
            .cloned()
            .collect();
        let changed: BTreeMap<String, Vec<u8>> = repair
            .files
            .into_iter()
            .filter(|(path, _)| path.starts_with("code/") || path.starts_with("drafts/"))
            .filter(|(path, bytes)| {
                self.state.index.get(path).map(String::as_str)
                    != Some(files::FileHash::of(bytes).as_str())
            })
            .collect();
        let mut conditions = self.conditions();
        let edit = format!(
            "changed {}",
            changed.keys().cloned().collect::<Vec<_>>().join(", ")
        );
        for mark in &repair.marks {
            let Some(c) = conditions.iter_mut().find(|c| c.number == mark.number) else {
                continue;
            };
            let refreshed = c.finding.source == DEPENDENCY
                && handed.contains(&document_file(&c.finding.document));
            let argued =
                mark.withdraw && !c.finding.from_check() && !mark.evidence.trim().is_empty();
            if changed.is_empty() && !refreshed && !argued && c.status != ConditionStatus::Edited {
                continue;
            }
            let how = if !changed.is_empty() {
                edit.as_str()
            } else if refreshed {
                "handed in again from the current code and runs"
            } else {
                "no file changed: the evidence says why the package can't change for it"
            };
            if c.status == ConditionStatus::Open {
                step(c, ConditionStatus::Edited, Actor::Repair, how);
            }
            if c.status == ConditionStatus::Edited && !mark.evidence.trim().is_empty() {
                step(
                    c,
                    ConditionStatus::SelfVerified,
                    Actor::Repair,
                    &mark.evidence,
                );
            }
        }
        (
            changed,
            ConditionsFile {
                schema: SCHEMA,
                conditions,
            },
        )
    }

    /// Judges every self-verified condition by its check or the Reviewer, and freezes any new check failure.
    pub(crate) fn closed(&self, closure: &Closure) -> ConditionsFile {
        use ConditionStatus::{Closed, Open, SelfVerified, WithdrawalProposed};
        let reports = self.reports(&closure.reports);
        let stale_documents = self.stale().documents;
        let mut conditions = self.conditions();
        for c in &mut conditions {
            let verdict = closure.verdicts.iter().find(|v| v.number == c.number);
            if c.finding.source == DEPENDENCY {
                if c.status == SelfVerified {
                    if stale_documents.iter().any(|k| *k == c.finding.document) {
                        step(
                            c,
                            Open,
                            Actor::Engine,
                            "the document still shows older code or runs",
                        );
                    } else {
                        step(
                            c,
                            Closed,
                            Actor::Engine,
                            "the document is made from the current code and runs",
                        );
                    }
                }
                continue;
            }
            if c.finding.from_check() {
                if c.status != SelfVerified {
                    continue;
                }
                let source = c.finding.source.clone();
                let still = reports
                    .get(&source)
                    .is_none_or(|r| r.findings_of(&source).iter().any(|f| f.id == c.finding.id));
                if still {
                    step(
                        c,
                        Open,
                        Actor::Engine,
                        &format!("the {source} check still fails"),
                    );
                } else {
                    step(
                        c,
                        Closed,
                        Actor::Engine,
                        &format!("the {source} check passes"),
                    );
                }
                continue;
            }
            match (c.status, verdict.map(|v| v.verdict)) {
                (SelfVerified, Some(Verdict::Fixed)) => {
                    let evidence = verdict.map(|v| v.evidence.trim()).unwrap_or_default();
                    if evidence.is_empty() {
                        step(
                            c,
                            Open,
                            Actor::Engine,
                            "the Reviewer says FIXED without evidence",
                        );
                    } else {
                        step(
                            c,
                            Closed,
                            Actor::Engine,
                            &format!("the Reviewer says FIXED: {evidence}"),
                        );
                    }
                }
                (SelfVerified, Some(Verdict::Withdraw)) => {
                    step(c, Open, Actor::Engine, "the Reviewer retracts it");
                    let evidence = verdict.map(|v| v.evidence.as_str()).unwrap_or_default();
                    step(c, WithdrawalProposed, Actor::Reviewer, evidence);
                }
                (SelfVerified, Some(Verdict::StillOpen)) => {
                    let evidence = verdict.map(|v| v.evidence.as_str()).unwrap_or_default();
                    step(
                        c,
                        Open,
                        Actor::Engine,
                        &format!("the Reviewer says STILL OPEN: {evidence}"),
                    );
                }
                (SelfVerified, None) => {
                    step(c, Open, Actor::Engine, "the Reviewer gave no verdict");
                }
                (Open, Some(Verdict::Withdraw)) => {
                    let evidence = verdict.map(|v| v.evidence.as_str()).unwrap_or_default();
                    step(c, WithdrawalProposed, Actor::Reviewer, evidence);
                }
                _ => {}
            }
        }
        for (name, report) in &reports {
            if report.judging() && !report.passed {
                for finding in report.findings_of(name) {
                    freeze(&mut conditions, finding);
                }
            }
        }
        for finding in self.dependency_findings() {
            freeze(&mut conditions, finding);
        }
        let diff = self.closure_diff();
        let judged = judged_files(&self.state.index);
        for text in &closure.findings {
            let finding = reviewer_finding(text, &judged);
            let file = document_file(&finding.document);
            let inside = diff
                .iter()
                .any(|change| change.path == file && quotes_a_change(change, &finding.evidence));
            if inside && !finding.rule.trim().is_empty() && !finding.evidence.trim().is_empty() {
                freeze(&mut conditions, finding);
            }
        }
        ConditionsFile {
            schema: SCHEMA,
            conditions,
        }
    }

    /// Settles each proposed withdrawal: Withdrawn when the second Reviewer agrees, otherwise Open again.
    pub(crate) fn second_reviewed(&self, opinions: &[SecondOpinion]) -> ConditionsFile {
        let mut conditions = self.conditions();
        for c in &mut conditions {
            if c.status != ConditionStatus::WithdrawalProposed {
                continue;
            }
            match opinions.iter().find(|o| o.number == c.number) {
                Some(o) if o.agrees => {
                    step(
                        c,
                        ConditionStatus::Withdrawn,
                        Actor::SecondReviewer,
                        &o.evidence,
                    );
                }
                Some(o) => step(c, ConditionStatus::Open, Actor::SecondReviewer, &o.evidence),
                None => step(
                    c,
                    ConditionStatus::Open,
                    Actor::SecondReviewer,
                    "the second Reviewer gave no answer",
                ),
            }
        }
        ConditionsFile {
            schema: SCHEMA,
            conditions,
        }
    }
}

/// A replay report as a closure compares it: output no document shows left out, and a varying sample's noise masked.
fn steady(report: Option<Vec<u8>>) -> Option<serde_json::Value> {
    let mut value: serde_json::Value = serde_json::from_slice(&report?).ok()?;
    let list = |value: &mut serde_json::Value, name: &str| {
        value
            .get_mut(name)
            .and_then(serde_json::Value::as_array_mut)
            .map(std::mem::take)
            .unwrap_or_default()
    };
    let mut tests = list(&mut value, "tests");
    for test in &mut tests {
        if let Some(fields) = test.as_object_mut() {
            fields.remove("output");
        }
    }
    let mut samples = list(&mut value, "samples");
    for sample in &mut samples {
        let varies = sample["varies"] == true;
        if sample["shown"].is_null() {
            if let Some(fields) = sample.as_object_mut() {
                fields.remove("output");
            }
        } else if let Some(serde_json::Value::String(output)) =
            sample.get_mut("output").filter(|_| varies)
        {
            *output = masked(output);
        }
    }
    if let Some(fields) = value.as_object_mut() {
        fields.insert("tests".to_string(), tests.into());
        fields.insert("samples".to_string(), samples.into());
    }
    Some(value)
}

/// A text with each memory address and each run of digits replaced by one #.
fn masked(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let hex = rest.starts_with("0x") && rest[2..].starts_with(|c: char| c.is_ascii_hexdigit());
        let (from, digit): (usize, fn(char) -> bool) = if hex {
            (2, |c| c.is_ascii_hexdigit())
        } else {
            (0, |c| c.is_ascii_digit())
        };
        if hex || c.is_ascii_digit() {
            let end = rest[from..]
                .find(|c: char| !digit(c))
                .map_or(rest.len(), |n| from + n);
            out.push('#');
            rest = &rest[end..];
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

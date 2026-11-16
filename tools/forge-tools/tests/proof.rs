//! The proof report: a week passes only when it is delivered as certified, nothing is open, no accepted text leaked and its usage is known and under target.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use course::{Course, PackageId};
use files::FileHash;
use forge_tools::proof::{STOP_TOKENS, TARGET_TOKENS, report};
use package::{
    Certificate, CheckVersion, Condition, ConditionStatus, ConditionsFile, Finding, Phase, State,
    UsageEntry, UsageLedger, UsageState, Whose,
};

/// One package's committed files, written with a state.json that indexes them, as package commits do.
struct Week {
    dir: std::path::PathBuf,
    files: BTreeMap<String, Vec<u8>>,
    phase: Phase,
    ledger: UsageLedger,
}

fn json<T: serde::Serialize>(value: &T) -> Vec<u8> {
    serde_json::to_vec_pretty(value).expect("JSON")
}

impl Week {
    /// P01 delivered as v1 from its drafts, with a certificate whose check versions are long out of date.
    fn delivered(course: &Path) -> Week {
        let mut files = BTreeMap::new();
        for kind in package::DOCUMENTS {
            let text = format!("# {kind}\n\nDelivered text.\n").into_bytes();
            files.insert(format!("drafts/{kind}.md"), text.clone());
            files.insert(format!("delivered/v1/{kind}.md"), text);
        }
        let page = b"<html>page</html>".to_vec();
        files.insert("page/page.html".to_string(), page.clone());
        files.insert("delivered/v1/page.html".to_string(), page);
        files.insert("delivered/current".to_string(), b"v1\n".to_vec());
        files.insert("code/main.py".to_string(), b"print(6)\n".to_vec());
        let mut week = Week {
            dir: course.join("packages/P01"),
            files,
            phase: Phase::Delivered,
            ledger: UsageLedger {
                schema: 1,
                entries: Vec::new(),
            },
        };
        week.certify("certificate.json");
        week.conditions(ConditionStatus::Closed);
        week
    }

    /// A certificate at this path binding the drafts, the page and the code as they are now.
    fn certify(&mut self, path: &str) {
        let bound = self
            .files
            .iter()
            .filter(|(p, _)| {
                p.starts_with("drafts/") || p.starts_with("code/") || *p == "page/page.html"
            })
            .map(|(p, b)| (p.clone(), FileHash::of(b).to_string()))
            .collect();
        let old = CheckVersion {
            implementation_hash: "0".repeat(64),
            rule_data_hash: "0".repeat(64),
            mode: "judging".to_string(),
        };
        let certificate = Certificate {
            schema: 1,
            package: "P01".to_string(),
            files: bound,
            checks: BTreeMap::from([("tone".to_string(), old)]),
            previous: None,
            evidence: BTreeMap::new(),
        };
        self.files.insert(path.to_string(), json(&certificate));
    }

    /// One condition, C1, at this status.
    fn conditions(&mut self, status: ConditionStatus) {
        let condition = Condition {
            number: 1,
            finding: Finding::new(
                "tone",
                "theory",
                "Intro",
                "tone",
                "a banned word",
                "drop it",
            ),
            status,
            tries: 0,
            log: Vec::new(),
        };
        let file = ConditionsFile {
            schema: 1,
            conditions: vec![condition],
        };
        self.files
            .insert("conditions.json".to_string(), json(&file));
    }

    /// A job a window took, its manifest's leak scan for this week, and its usage in these states.
    fn job(&mut self, job: &str, role: &str, tokens: [(Whose, u64, UsageState); 2], scanned: &str) {
        let folder = self.dir.join("sessions").join(job);
        fs::create_dir_all(&folder).expect("the job folder");
        let manifest = agents::InputManifest {
            schema: 1,
            job_id: job.to_string(),
            files: Vec::new(),
            leak_scan: Some(agents::LeakScan {
                week: scanned.to_string(),
                sentences: 40,
            }),
        };
        fs::write(folder.join("manifest.json"), json(&manifest)).expect("the manifest");
        let ticket = agents::JobTicket {
            job_id: job.to_string(),
            package: "P01".to_string(),
            role: role.to_string(),
            staging_folder: folder.join("staging"),
            brief_path: folder.join("staging/brief.md"),
            reply_schema_path: None,
            continue_helper: None,
            posted_unix: 1_000,
        };
        fs::write(folder.join("job.json"), json(&ticket)).expect("the ticket");
        let course = self
            .dir
            .parent()
            .and_then(Path::parent)
            .expect("the course");
        let taken = agents::FileDesk::new(course).take(job, "codex", 1_100);
        assert!(
            matches!(&taken, Ok(agents::Taken::Job(t)) if t.job_id == job),
            "{taken:?}"
        );
        for (whose, count, state) in tokens {
            self.ledger.entries.push(UsageEntry {
                session_id: job.to_string(),
                whose,
                role: role.to_string(),
                tool: "codex".to_string(),
                model: "gpt-6-luna".to_string(),
                input_tokens: count,
                cached_input_tokens: 0,
                output_tokens: 0,
                taken_unix: 1_100,
                handed_in_unix: Some(1_200),
                state,
            });
        }
    }

    /// Writes every file and a state.json indexing each by its hash.
    fn write(&mut self) {
        self.files
            .insert("usage.json".to_string(), json(&self.ledger));
        for (path, bytes) in &self.files {
            let target = self.dir.join(path);
            fs::create_dir_all(target.parent().expect("a folder")).expect("the folder");
            fs::write(target, bytes).expect("the file");
        }
        let state = State {
            schema: 1,
            package: "P01".to_string(),
            phase: self.phase,
            step: 40,
            usage_steps: 0,
            requested: true,
            version: 1,
            index: self
                .files
                .iter()
                .map(|(p, b)| (p.clone(), FileHash::of(b).to_string()))
                .collect(),
        };
        fs::write(self.dir.join("state.json"), json(&state)).expect("state.json");
    }
}

/// The fixture course as a proof course, or not.
fn proof_course(proof: bool) -> (testkit::TempDir, Course, PackageId) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let path = dir.path().join("course.json");
    let text = fs::read_to_string(&path).expect("course.json");
    fs::write(
        &path,
        text.replace("\"proof\": false", &format!("\"proof\": {proof}")),
    )
    .expect("course.json");
    let course = Course::open(dir.path()).expect("the course loads");
    let id = PackageId::parse(&course, "P01").expect("P01");
    (dir, course, id)
}

const KNOWN: UsageState = UsageState::Known;

#[test]
fn proof_report_fails_a_week_over_the_token_target_or_with_unknown_usage() {
    assert_eq!(TARGET_TOKENS, package::USAGE_TARGET_TOKENS);
    let (dir, course, id) = proof_course(true);
    let mut week = Week::delivered(dir.path());
    week.job(
        "P01-v1-0002-write-code-a1",
        "write-code",
        [
            (Whose::Helper, 5_000_000, KNOWN),
            (Whose::Window, 1_000_000, KNOWN),
        ],
        "P01",
    );
    week.write();
    let passing = report(&course, &id);
    assert_eq!(passing.failures(), Vec::<String>::new(), "{passing}");
    assert_eq!(passing.tokens, 6_000_000, "the window's turns count too");
    assert_eq!(passing.tokens_by_role["write-code"], 6_000_000);

    week.job(
        "P01-v1-0003-write-theory-a1",
        "write-theory",
        [(Whose::Helper, 6_000_000, KNOWN), (Whose::Window, 1, KNOWN)],
        "P01",
    );
    week.write();
    let over = report(&course, &id);
    assert_eq!(
        over.failures(),
        ["it used 12,000,001 tokens, past the target of 12,000,000"]
    );

    week.job(
        "P01-v1-0004-review-a1",
        "review",
        [
            (Whose::Helper, 0, UsageState::Unknown),
            (Whose::Window, 0, UsageState::Pending),
        ],
        "P01",
    );
    week.write();
    let unknown = report(&course, &id);
    assert_eq!(
        unknown.failures()[1..],
        [
            "usage is still pending for P01-v1-0004-review-a1; start the week again once its windows close, so forge reads it",
            "usage is unknown for P01-v1-0004-review-a1",
        ]
    );

    week.ledger
        .entries
        .retain(|e| e.session_id != "P01-v1-0004-review-a1");
    week.write();
    let unread = report(&course, &id);
    assert!(
        unread
            .failures()
            .iter()
            .any(|f| f.starts_with("usage is still pending for P01-v1-0004-review-a1")),
        "a job a window took with no usage read yet is pending: {unread}"
    );

    week.ledger.entries[0].input_tokens = STOP_TOKENS;
    week.write();
    let stopped = report(&course, &id);
    assert!(
        stopped
            .failures()
            .iter()
            .any(|f| f.contains("24 million stop rule")),
        "{stopped}"
    );
}

#[test]
fn proof_report_holds_a_week_to_its_certificate_conditions_and_leak_scan() {
    let (dir, course, id) = proof_course(true);
    let mut week = Week::delivered(dir.path());
    week.job(
        "P01-v1-0002-write-code-a1",
        "write-code",
        [(Whose::Helper, 10, KNOWN), (Whose::Window, 1, KNOWN)],
        "P01",
    );
    week.write();
    assert!(report(&course, &id).failures().is_empty());

    week.files.insert(
        "delivered/v1/page.html".to_string(),
        b"<html>other</html>".to_vec(),
    );
    week.write();
    assert_eq!(
        report(&course, &id).failures(),
        ["its delivered files don't match its certificate: page.html"]
    );

    week.files.insert(
        "tailoring.json".to_string(),
        br#"{"schema": 1, "attempts": [], "newest": 1}"#.to_vec(),
    );
    week.files
        .insert("page/page.html".to_string(), b"<html>other</html>".to_vec());
    week.certify("tailoring/a1/certificate.json");
    week.write();
    assert!(
        report(&course, &id).failures().is_empty(),
        "a tailored version is held to its attempt's certificate"
    );

    fs::write(
        dir.path().join("packages/P01/delivered/v1/theory.md"),
        "changed",
    )
    .expect("write");
    assert_eq!(
        report(&course, &id).failures(),
        ["its delivered files don't match its certificate: theory.md"]
    );
    week.write();

    week.conditions(ConditionStatus::SelfVerified);
    week.job(
        "P01-v1-0005-write-practical-a1",
        "write-practical",
        [(Whose::Helper, 10, KNOWN), (Whose::Window, 1, KNOWN)],
        "W02",
    );
    week.phase = Phase::Committed;
    week.write();
    assert_eq!(
        report(&course, &id).failures(),
        [
            "it is committed, not delivered",
            "conditions are still open: C1",
            "its leak scan didn't pass: no passing scan for P01 in P01-v1-0005-write-practical-a1",
        ]
    );

    let (plain_dir, plain, plain_id) = proof_course(false);
    let mut plain_week = Week::delivered(plain_dir.path());
    plain_week.write();
    assert_eq!(
        report(&plain, &plain_id).failures(),
        ["its leak scan didn't pass: the course isn't a proof course, so no job was scanned"]
    );
}

#[test]
fn proof_report_fails_a_week_whose_evidence_is_missing_or_changed() {
    let (dir, course, id) = proof_course(true);
    let folder = dir.path().join("packages/P01");
    let mut week = Week::delivered(dir.path());
    week.write();
    assert_eq!(
        report(&course, &id).failures(),
        ["its leak scan didn't pass: no job's inputs were scanned"],
        "a delivered week ran jobs"
    );

    week.job(
        "P01-v1-0002-write-code-a1",
        "write-code",
        [(Whose::Helper, 10, KNOWN), (Whose::Window, 1, KNOWN)],
        "P01",
    );
    week.write();
    assert!(report(&course, &id).failures().is_empty());

    fs::remove_file(folder.join("conditions.json")).expect("remove");
    assert_eq!(
        report(&course, &id).failures(),
        ["conditions.json is missing or changed since it was committed"]
    );
    week.write();

    fs::write(folder.join("usage.json"), "{}").expect("write");
    assert_eq!(
        report(&course, &id).failures()[0],
        "usage.json is missing or changed since it was committed"
    );
    week.write();

    fs::remove_dir_all(folder.join("sessions")).expect("remove");
    assert_eq!(
        report(&course, &id).failures(),
        ["its leak scan didn't pass: no passing scan for P01 in P01-v1-0002-write-code-a1"],
        "each job the ledger names needs its scanned manifest"
    );
}

#[test]
fn proof_report_command_exits_with_a_failure_unless_every_week_passes() {
    let (dir, _course, _id) = proof_course(true);
    let mut week = Week::delivered(dir.path());
    week.job(
        "P01-v1-0002-write-code-a1",
        "write-code",
        [(Whose::Helper, 10, KNOWN), (Whose::Window, 1, KNOWN)],
        "P01",
    );
    week.write();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_forge-tools"))
            .args(["proof-report", "P01"])
            .env("FORGE_COURSE_DIR", dir.path())
            .output()
            .expect("forge-tools runs")
    };
    let passed = run();
    let said = String::from_utf8_lossy(&passed.stdout);
    assert!(passed.status.success(), "{said}");
    assert!(
        said.contains("P01 passes") && said.contains("write-code 11"),
        "{said}"
    );

    week.phase = Phase::Committed;
    week.write();
    let failed = run();
    let said = String::from_utf8_lossy(&failed.stdout);
    assert_eq!(failed.status.code(), Some(1), "{said}");
    assert!(
        said.contains("P01 fails") && said.contains("not delivered"),
        "{said}"
    );
}

//! The leak scan: a proof week's own accepted sentences stop its job before anything is posted.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use agents::{
    AgentError, AgentJob, AgentRequest, AgentSettings, Agents, KnownSource, LeakGuard, Timing,
};
use testkit::{FakeDesk, TempDir};

const LEAKED: &str = "**The orange lantern** swings above the quiet harbour, while the tide rolls slowly out to sea!";
const PLAN_LINE: &str = "A function that doubles a number returns twice the value you hand it.";
const SHARED_WITH_P02: &str = "Every week starts with the same promise: we build small things that work and we test them first.";

fn private() -> PathBuf {
    testkit::fixtures_dir().join("private-mini")
}

fn request(inputs: &[(&str, &str)]) -> AgentRequest {
    AgentRequest {
        package: "P01".to_string(),
        version: 1,
        step: 4,
        job: AgentJob::WriteDocument("theory"),
        inputs: inputs
            .iter()
            .map(|(path, text)| ((*path).to_string(), text.as_bytes().to_vec()))
            .collect(),
        line_targets: BTreeMap::new(),
        deadline_unix: None,
        continue_helper: None,
        resume: 0,
        rules: Vec::new(),
    }
}

/// A design folder whose plan repeats one accepted sentence, as real plans do.
fn design() -> TempDir {
    let dir = TempDir::new("design").expect("a design folder");
    let plan = serde_json::json!({"concepts": [{"text": format!("Intro.\n{PLAN_LINE}")}]});
    fs::write(dir.path().join("P01.json"), plan.to_string()).expect("a plan");
    dir
}

struct Run {
    desk: FakeDesk,
    desk_dir: TempDir,
    result: Result<agents::SessionOutcome, AgentError>,
}

fn run(guard: LeakGuard, request: &AgentRequest) -> Run {
    let desk = FakeDesk::default();
    let desk_dir = TempDir::new("desk").expect("a desk folder");
    let agents = Agents::new(
        desk.clone(),
        AgentSettings {
            desk_dir: desk_dir.path().to_path_buf(),
            job_minutes: 30,
            poll_every: Duration::ZERO,
        },
    )
    .with_leak_guard(guard);
    let timing = Timing {
        now_unix: &|| 1_000,
        sleep: &|_| {},
    };
    let result = agents.run(request, &timing);
    Run {
        desk,
        desk_dir,
        result,
    }
}

fn posted_nothing(run: &Run) {
    assert!(run.desk.roles().is_empty(), "a job was posted");
    let staged = fs::read_dir(run.desk_dir.path())
        .expect("the desk folder")
        .count();
    assert_eq!(staged, 0, "a staging folder was made");
}

fn proof_guard(design: &TempDir) -> LeakGuard {
    LeakGuard::proof(
        Some(private()),
        vec![KnownSource {
            week: None,
            root: design.path().to_path_buf(),
        }],
    )
}

#[test]
fn leak_scan_stops_a_job_with_accepted_text() {
    let design = design();
    let leaking = request(&[
        ("code/double.py", "print(2 * 3)\n"),
        ("prior/notes.md", &format!("# Notes\n\n{LEAKED}\n")),
    ]);
    let run = run(proof_guard(&design), &leaking);
    match &run.result {
        Err(AgentError::LeakFound { job_id, input }) => {
            assert_eq!(input, "prior/notes.md");
            assert_eq!(job_id, "P01-v1-0004-write-theory-a1");
        }
        other => panic!("expected LeakFound, got {other:?}"),
    }
    posted_nothing(&run);
}

#[test]
fn accepted_text_inside_a_json_value_is_found() {
    let design = design();
    let json = serde_json::json!({"note": format!("Seen.\n{LEAKED}")}).to_string();
    let run_json = run(
        proof_guard(&design),
        &request(&[("conditions.json", &json)]),
    );
    assert!(
        matches!(&run_json.result, Err(AgentError::LeakFound { input, .. }) if input == "conditions.json"),
        "{:?}",
        run_json.result
    );
    posted_nothing(&run_json);
}

#[test]
fn sentences_forge_already_shares_are_no_leak() {
    let design = design();
    let clean = request(&[
        ("plan.md", PLAN_LINE),
        ("prior/P02/theory.md", SHARED_WITH_P02),
        ("notes.md", "The orange lantern swings."),
        (
            "README.md",
            "Notes are not accepted text, and nothing in them is ever searched for by the scan.",
        ),
    ]);
    let run = run(proof_guard(&design), &clean);
    assert!(run.result.is_ok(), "{:?}", run.result);
    assert_eq!(run.desk.roles(), vec!["write-theory"]);
}

#[test]
fn a_proof_course_without_its_private_folder_posts_no_job() {
    let design = design();
    let unset = run(LeakGuard::proof(None, Vec::new()), &request(&[]));
    assert!(
        matches!(&unset.result, Err(AgentError::PrivateCorpusMissing { path }) if path == &PathBuf::from("FORGE_PRIVATE_DIR"))
    );
    posted_nothing(&unset);

    let mut other_week = request(&[]);
    other_week.package = "P03".to_string();
    let absent = run(proof_guard(&design), &other_week);
    let Err(error @ AgentError::PrivateCorpusMissing { path }) = &absent.result else {
        panic!("expected PrivateCorpusMissing, got {:?}", absent.result);
    };
    assert_eq!(path, &PathBuf::from("accepted/p03"));
    assert!(
        !error
            .to_string()
            .contains(&private().to_string_lossy().to_string()),
        "the error names the private folder's path"
    );
    posted_nothing(&absent);
}

#[test]
fn a_course_that_is_not_a_proof_course_scans_nothing() {
    let run = run(LeakGuard::off(), &request(&[("prior/notes.md", LEAKED)]));
    assert!(run.result.is_ok(), "{:?}", run.result);
}

/// Every file under a folder, as package paths relative to `base`.
fn files(base: &std::path::Path, root: &std::path::Path, into: &mut BTreeMap<String, Vec<u8>>) {
    for entry in fs::read_dir(root).expect("a folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(base, &path, into);
        } else {
            let name = path
                .strip_prefix(base)
                .expect("under the base")
                .to_string_lossy()
                .to_string();
            into.insert(name, fs::read(&path).expect("a file"));
        }
    }
}

#[test]
#[ignore = "reads the owner's private folder and an imported proof course"]
fn the_real_weeks_pass_shared_work_and_stop_their_own_text() {
    let (Some(private_dir), Some(course)) = (
        std::env::var_os("FORGE_PRIVATE_DIR").map(PathBuf::from),
        std::env::var_os("FORGE_COURSE_DIR").map(PathBuf::from),
    ) else {
        return;
    };
    let design = course.join("design");
    let prior = design.join("prior");
    let weeks: Vec<String> = fs::read_dir(&prior)
        .expect("design/prior")
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    let mut known: Vec<KnownSource> = weeks
        .iter()
        .map(|w| KnownSource {
            week: Some(w.clone()),
            root: prior.join(w),
        })
        .collect();
    for shared in ["curriculum", "templates", "tone", "visualizations"] {
        known.push(KnownSource {
            week: None,
            root: design.join(shared),
        });
    }
    let desk_dir = TempDir::new("desk").expect("a desk folder");
    let agents = Agents::new(
        FakeDesk::default(),
        AgentSettings {
            desk_dir: desk_dir.path().to_path_buf(),
            job_minutes: 30,
            poll_every: Duration::ZERO,
        },
    )
    .with_leak_guard(LeakGuard::proof(Some(private_dir), known));
    let timing = Timing {
        now_unix: &|| 1_000,
        sleep: &|_| {},
    };
    let mut shared = BTreeMap::new();
    for folder in ["curriculum", "templates", "tone", "visualizations"] {
        files(&design, &design.join(folder), &mut shared);
    }
    assert!(weeks.len() >= 30, "every accepted week was imported");
    for week in &weeks {
        let mut inputs = shared.clone();
        for other in weeks.iter().filter(|w| *w != week) {
            files(&design, &prior.join(other), &mut inputs);
        }
        let mut clean = request(&[]);
        clean.package.clone_from(week);
        clean.inputs = inputs;
        let passed = agents.run(&clean, &timing);
        assert!(passed.is_ok(), "{week}: {passed:?}");

        let mut own = request(&[]);
        own.package.clone_from(week);
        files(&design, &prior.join(week), &mut own.inputs);
        own.inputs
            .retain(|name, _| name.ends_with(".md") && !name.contains("/code/"));
        let stopped = agents.run(&own, &timing);
        assert!(
            matches!(stopped, Err(AgentError::LeakFound { .. })),
            "{week}: its own text passed"
        );
    }
}

#[test]
fn an_accepted_sentence_wrapped_onto_two_lines_is_still_found() {
    let design = design();
    let wrapped = LEAKED.replacen(" while ", "\nwhile ", 1);
    assert_ne!(wrapped, LEAKED);
    let leaking = request(&[("prior/notes.md", &format!("# Notes\n\n{wrapped}\n"))]);
    let run = run(proof_guard(&design), &leaking);
    assert!(
        matches!(&run.result, Err(AgentError::LeakFound { input, .. }) if input == "prior/notes.md"),
        "{:?}",
        run.result
    );
    posted_nothing(&run);
}

#[test]
fn a_sentence_wrapped_right_under_a_heading_is_still_found() {
    let design = design();
    let wrapped = LEAKED.replacen(" while ", "\nwhile ", 1);
    let leaking = request(&[(
        "prior/notes.md",
        &format!("# Notes\n{wrapped}\n- an item\n"),
    )]);
    let run = run(proof_guard(&design), &leaking);
    assert!(
        matches!(&run.result, Err(AgentError::LeakFound { input, .. }) if input == "prior/notes.md"),
        "{:?}",
        run.result
    );
}

#[test]
fn a_sentence_wrapped_inside_a_tilde_fence_is_still_found() {
    let design = design();
    let wrapped = LEAKED.replacen(" while ", "\nwhile ", 1);
    let leaking = request(&[(
        "prior/notes.md",
        &format!("# Notes\n~~~text\n{wrapped}\n~~~\n- an item\n"),
    )]);
    let run = run(proof_guard(&design), &leaking);
    assert!(
        matches!(&run.result, Err(AgentError::LeakFound { input, .. }) if input == "prior/notes.md"),
        "{:?}",
        run.result
    );
}

#[test]
fn an_accepted_code_line_is_no_leak_but_its_comment_prose_is() {
    let design = design();
    let code = "from tenacity import AsyncRetrying, retry_if_exception, stop_after_attempt, wait_random_exponential\n\n\
                def fetch_json(url: str, attempts: int = 3, timeout: float = 5.0) -> dict[str, object]:\n    return {}\n";
    let clean = run(proof_guard(&design), &request(&[("code/fetch.py", code)]));
    assert!(
        clean.result.is_ok(),
        "an import line and a signature are code: {:?}",
        clean.result
    );

    let commented = format!(
        "{code}# Retry only the failures that waiting can fix, never a request the server refused outright.\n"
    );
    let leaking = run(
        proof_guard(&design),
        &request(&[("code/fetch.py", &commented)]),
    );
    assert!(
        matches!(&leaking.result, Err(AgentError::LeakFound { input, .. }) if input == "code/fetch.py"),
        "{:?}",
        leaking.result
    );
    posted_nothing(&leaking);
}

#[test]
fn a_code_block_written_as_the_accepted_week_wrote_it_is_no_leak() {
    let design = design();
    let class = "@dataclass\nclass Stats:\n    attempts: int = 0\n    retries: int = 0\n    breaker_state: str = \"CLOSED\"\n";
    let private = TempDir::new("private").expect("a private folder");
    let week = private.path().join("accepted/p01");
    fs::create_dir_all(&week).expect("a week folder");
    let accepted = format!("# P01 Practical\n\n```python\n{class}```\n\n{LEAKED}\n");
    fs::write(week.join("p01_practical.md"), accepted).expect("an accepted Practical");
    let guard = || {
        LeakGuard::proof(
            Some(private.path().to_path_buf()),
            vec![KnownSource {
                week: None,
                root: design.path().to_path_buf(),
            }],
        )
    };

    let draft = format!("# Practical\n\n```python\n{class}```\n");
    let clean = run(guard(), &request(&[("drafts/practical.md", &draft)]));
    assert!(
        clean.result.is_ok(),
        "short lines of code are no sentence: {:?}",
        clean.result
    );

    let commented = format!("# Practical\n\n```python\n{class}# {LEAKED}\n```\n");
    let leaking = run(guard(), &request(&[("drafts/practical.md", &commented)]));
    assert!(
        matches!(&leaking.result, Err(AgentError::LeakFound { input, .. }) if input == "drafts/practical.md"),
        "a comment's prose is still found: {:?}",
        leaking.result
    );
}

#[test]
fn an_accepted_sentence_with_an_escaped_apostrophe_is_still_found() {
    let design = design();
    let code = "def fetch():\n    \"\"\"Don\\'t retry a request that the server has already refused.\"\"\"\n";
    let run = run(proof_guard(&design), &request(&[("code/fetch.py", code)]));
    assert!(
        matches!(&run.result, Err(AgentError::LeakFound { input, .. }) if input == "code/fetch.py"),
        "{:?}",
        run.result
    );
}

#[test]
fn a_posted_proof_job_records_its_leak_scan_in_its_manifest() {
    let design = design();
    let course = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let desk_dir = TempDir::new("desk").expect("a desk folder");
    let agents = Agents::new(
        agents::FileDesk::new(course.path()),
        AgentSettings {
            desk_dir: desk_dir.path().to_path_buf(),
            job_minutes: 30,
            poll_every: Duration::ZERO,
        },
    )
    .with_leak_guard(proof_guard(&design));
    let mut job = request(&[("code/double.py", "print(2 * 3)\n")]);
    job.deadline_unix = Some(5_000);
    let stop = std::cell::Cell::new(false);
    let now = || if stop.get() { 10_000 } else { 1_000 };
    let sleep = |_: Duration| stop.set(true);
    let timing = Timing {
        now_unix: &now,
        sleep: &sleep,
    };
    let _ended = agents.run(&job, &timing);
    let manifests = agents::session_manifests(course.path(), "P01");
    assert_eq!(manifests.len(), 1, "one job was posted");
    let manifest: agents::InputManifest =
        serde_json::from_slice(manifests.values().next().expect("a manifest")).expect("JSON");
    let scan = manifest.leak_scan.expect("the scan it passed");
    assert_eq!(scan.week, "P01");
    assert!(scan.sentences > 0);
}

#[test]
fn a_job_folder_without_a_readable_manifest_is_kept_empty() {
    let course = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let sessions = course.path().join("packages/P01/sessions");
    std::fs::create_dir_all(sessions.join("P01-v1-0001-write-code-a1")).expect("a job folder");
    let manifests = agents::session_manifests(course.path(), "P01");
    assert_eq!(
        manifests.get("P01-v1-0001-write-code-a1").map(Vec::len),
        Some(0),
        "kept, so No accepted text flags it"
    );
}

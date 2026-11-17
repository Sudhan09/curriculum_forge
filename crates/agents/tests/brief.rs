//! Each job's brief lists only its own inputs, states its limits, and names every field of its reply schema.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::time::Duration;

use agents::{AgentJob, AgentRequest, AgentSettings, Agents, JOBS, Timing, reply};
use serde_json::Value;
use testkit::{FakeDesk, TempDir};

/// The inputs the engine hands each job, as the engine's steps build them.
fn inputs_for(job: AgentJob) -> Vec<&'static str> {
    match job {
        AgentJob::WriteCode => vec!["brief.json", "pictures.json"],
        AgentJob::WriteDocument(_) => vec![
            "brief.json",
            "build-ship.md",
            "pictures.json",
            "code/tool.py",
            "code/drills/bug1.py",
            "runs/a1.json",
            "drafts/theory.md",
            "template.md",
            "tone.md",
        ],
        AgentJob::Repair => vec![
            "brief.json",
            "pictures.json",
            "conditions.json",
            "drafts/theory.md",
            "code/tool.py",
            "runs/a1.json",
            "replay/report.json",
            "tone.md",
        ],
        AgentJob::Coach => vec!["drafts/theory.md", "profile.json", "tone.md"],
        AgentJob::Review => vec![
            "drafts/theory.md",
            "code/tool.py",
            "brief.json",
            "tone.md",
            "check-context.json",
            "replay/report.json",
            "previous/theory.md",
            "templates/theory.md",
            "leads.json",
        ],
        AgentJob::Close => vec![
            "conditions.json",
            "diff/before/drafts/theory.md",
            "diff/after/drafts/theory.md",
            "brief.json",
            "tone.md",
            "check-context.json",
            "templates/theory.md",
            "replay/report.json",
        ],
        AgentJob::SecondReview => vec!["conditions.json", "drafts/theory.md", "code/tool.py"],
        AgentJob::Tailor => vec!["drafts/theory.md", "results/run.json"],
    }
}

fn request(job: AgentJob, line_targets: &[(&str, u32)]) -> AgentRequest {
    AgentRequest {
        package: "P01".to_string(),
        version: 1,
        step: 3,
        job,
        inputs: inputs_for(job)
            .into_iter()
            .map(|path| (path.to_string(), b"{}".to_vec()))
            .collect(),
        line_targets: line_targets
            .iter()
            .map(|(kind, lines)| ((*kind).to_string(), *lines))
            .collect(),
        deadline_unix: None,
        continue_helper: None,
        resume: 0,
        rules: Vec::new(),
    }
}

/// Posts the job to a fake desk and returns its staging folder's brief and reply schema.
fn staged(request: &AgentRequest) -> (String, String) {
    let desk_dir = TempDir::new("desk").expect("a desk folder");
    let agents = Agents::new(
        FakeDesk::default(),
        AgentSettings {
            desk_dir: desk_dir.path().to_path_buf(),
            job_minutes: 30,
            poll_every: Duration::ZERO,
        },
    );
    let timing = Timing {
        now_unix: &|| 1_000,
        sleep: &|_| {},
    };
    let outcome = agents.run(request, &timing).expect("the job is answered");
    let folder = desk_dir.path().join(&outcome.job_id);
    (
        fs::read_to_string(folder.join("brief.md")).expect("the brief"),
        fs::read_to_string(folder.join("reply.schema.json")).expect("the reply schema"),
    )
}

/// The `inputs/...` paths a brief's text names in backticks.
fn named_inputs(brief: &str) -> Vec<String> {
    brief
        .split('`')
        .enumerate()
        .filter(|(i, span)| i % 2 == 1 && span.starts_with("inputs/"))
        .map(|(_, span)| span.trim_start_matches("inputs/").to_string())
        .collect()
}

#[test]
fn each_job_brief_lists_only_its_own_inputs() {
    for job in JOBS {
        let request = request(job, &[]);
        let (brief, _) = staged(&request);
        let id = agents::job_id(&request, 1);
        assert!(brief.starts_with(&format!("Job {id}\n")), "{}", job.role());
        let listed: BTreeSet<String> = brief
            .lines()
            .filter_map(|l| l.strip_prefix("- inputs/"))
            .map(str::to_string)
            .collect();
        let given: BTreeSet<String> = request.inputs.keys().cloned().collect();
        assert_eq!(listed, given, "{} lists other inputs", job.role());
        for name in named_inputs(&brief) {
            let found = if name.ends_with('/') {
                given.iter().any(|g| g.starts_with(&name))
            } else {
                given.contains(&name)
            };
            assert!(
                found,
                "{} names inputs/{name}, which it isn't given",
                job.role()
            );
        }
    }
}

#[test]
fn a_writing_brief_states_its_line_target_and_the_word_limits() {
    let (theory, _) = staged(&request(
        AgentJob::WriteDocument("theory"),
        &[("theory", 500)],
    ));
    assert!(theory.contains("The theory document has at most 500 lines of text"));
    assert!(
        !theory.contains("practical document has"),
        "only its own target"
    );
    assert!(theory.contains(&format!("at most {} words", course::SENTENCE_WORDS)));
    assert!(theory.contains(&format!(
        "at most {} words; there is no minimum",
        course::CONCEPT_WORDS
    )));
    let (review, _) = staged(&request(AgentJob::Review, &[]));
    assert!(!review.contains("## Limits"), "a review has no limits");
    let (answers, _) = staged(&request(AgentJob::WriteDocument("answers"), &[]));
    assert!(answers.contains("The answers document has no line limit"));
    assert!(!answers.contains("lines of text"), "no line ceiling");
    assert!(answers.contains(&format!("at most {} words", course::SENTENCE_WORDS)));
    let both = [("theory", 500), ("practical", 500)];
    let (repair, _) = staged(&request(AgentJob::Repair, &both));
    assert!(repair.contains("The practical document has at most 500 lines of text"));
    assert!(repair.contains("The answers document has no line limit"));
}

#[test]
fn the_briefs_say_what_the_sealed_lab_cannot_make() {
    for job in JOBS {
        let (brief, _) = staged(&request(job, &[]));
        assert!(brief.contains("Never run the code"), "{}", job.role());
        assert!(
            brief.contains("what it cut you haven't read"),
            "{}",
            job.role()
        );
        assert!(!brief.contains("few steps"), "{}", job.role());
        let judges_or_writes = !matches!(job, AgentJob::Coach | AgentJob::Tailor);
        assert!(
            !judges_or_writes || brief.contains("no network"),
            "{} isn't told the lab is sealed",
            job.role()
        );
    }
    let (review, _) = staged(&request(AgentJob::Review, &[]));
    assert!(review.contains("is never a finding"));
    assert!(review.contains("Read every line of the three drafts"));
    let (code, _) = staged(&request(AgentJob::WriteCode, &[]));
    assert!(code.contains("runs it twice"));
    assert!(code.contains("a one-line docstring in your own words"));
    assert!(code.contains("No test waits on real time"));
    let (close, _) = staged(&request(AgentJob::Close, &[]));
    assert!(close.contains("asks for a result the sealed lab can't make"));
    let (repair, _) = staged(&request(AgentJob::Repair, &[]));
    assert!(repair.contains("Copy it there from"));
    assert!(repair.contains("so the Reviewer can withdraw it"));
    assert!(review.contains("a finding on the code when no\n  recorded run prints it"));
    let (coach, _) = staged(&request(AgentJob::Coach, &[]));
    assert!(coach.contains("Never add a weekday"));
}

#[test]
fn the_briefs_name_the_concept_ending_and_the_debrief_anchors() {
    let (theory, _) = staged(&request(AgentJob::WriteDocument("theory"), &[]));
    assert!(theory.contains("A concept ends on its one question"));
    assert!(theory.contains("nothing follows the answer"));
    let (practical, _) = staged(&request(AgentJob::WriteDocument("practical"), &[]));
    assert!(practical.contains("[[weekNN_answers#Bug N|Bug N debrief]]"));
    assert!(practical.contains("The debug round's bugs are the drills"));
    assert!(practical.contains("all the code its `Write:` line asks for"));
    let (answers, _) = staged(&request(AgentJob::WriteDocument("answers"), &[]));
    assert!(answers.contains("exactly `### Bug N` or `### GN`"));
    assert!(answers.contains("`## Navigate answer keys`, `## Break it debriefs`"));
    let (code, _) = staged(&request(AgentJob::WriteCode, &[]));
    assert!(code.contains("Build every rule the plan's `notes` state"));
}

#[test]
fn each_writer_words_the_templates_sample_lines_itself() {
    for kind in ["theory", "practical", "answers"] {
        let (brief, _) = staged(&request(AgentJob::WriteDocument(kind), &[]));
        assert!(brief.contains("Word every sentence yourself"), "{kind}");
    }
}

#[test]
fn each_writer_checks_its_draft_against_the_rules_before_handing_in() {
    for job in [
        AgentJob::WriteDocument("theory"),
        AgentJob::WriteDocument("practical"),
        AgentJob::WriteDocument("answers"),
        AgentJob::WriteCode,
    ] {
        let (brief, _) = staged(&request(job, &[]));
        assert!(brief.contains("Before you hand in"), "{}", job.role());
    }
}

/// Every field name a schema defines, at any depth.
fn fields(schema: &Value, into: &mut BTreeSet<String>) {
    match schema {
        Value::Object(map) => {
            if let Some(Value::Object(properties)) = map.get("properties") {
                into.extend(properties.keys().cloned());
            }
            for value in map.values() {
                fields(value, into);
            }
        }
        Value::Array(items) => items.iter().for_each(|v| fields(v, into)),
        _ => {}
    }
}

#[test]
fn each_brief_names_every_field_of_its_reply_and_carries_its_schema() {
    for job in JOBS {
        let (brief, schema) = staged(&request(job, &[]));
        assert_eq!(schema, reply::schema_json(job), "{}", job.role());
        let mut names = BTreeSet::new();
        fields(
            &serde_json::from_str(&schema).expect("the schema is JSON"),
            &mut names,
        );
        assert!(names.contains("files"));
        assert!(
            brief.contains("is listed as drafts/theory.md"),
            "{} never shows a package path",
            job.role()
        );
        for name in names {
            assert!(
                brief.contains(&format!("`{name}`")),
                "{}'s brief never names {name}",
                job.role()
            );
        }
    }
}

#[test]
fn every_canned_reply_fits_its_role_and_a_wrong_one_is_named() {
    let replies = testkit::fixtures_dir().join("replies");
    for entry in fs::read_dir(&replies)
        .expect("the canned replies")
        .flatten()
    {
        let role = entry.file_name().to_string_lossy().to_string();
        let job = AgentJob::from_role(&role).expect("a role forge posts");
        let (canned, _) = testkit::canned(&role);
        reply::check(job, &canned).expect("the canned reply fits");
    }
    let missing: BTreeMap<&str, Vec<String>> = BTreeMap::from([("files", Vec::new())]);
    let error = reply::check(
        AgentJob::Review,
        &serde_json::to_value(missing).expect("JSON"),
    )
    .expect_err("a review without findings");
    assert!(error.contains("findings"), "{error}");
    let loose = serde_json::json!({"files": [], "verdicts": [{"number": 1, "verdict": "STILL OPEN", "evidence": "x"}], "findings": []});
    assert!(reply::check(AgentJob::Close, &loose).is_err());
}

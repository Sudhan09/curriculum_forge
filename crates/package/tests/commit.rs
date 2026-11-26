//! A crash at any point of a commit leaves either the old step or the whole new one.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::collections::BTreeMap;
use std::fs;

use course::{Course, PackageId};
use package::{CommitStage, Package, Phase};

struct Fixture {
    _dir: testkit::TempDir,
    course: Course,
    id: PackageId,
}

fn fixture() -> Fixture {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let course = Course::open(dir.path()).expect("the fixture course loads");
    let id = PackageId::parse(&course, "P01").expect("P01 exists");
    Fixture {
        _dir: dir,
        course,
        id,
    }
}

fn one_file(path: &str, text: &str) -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([(path.to_string(), text.as_bytes().to_vec())])
}

fn step_once(stage: CommitStage) -> (Fixture, Package) {
    let f = fixture();
    let mut package = Package::open(&f.course, &f.id).expect("open P01");
    let mut next = package.state().clone();
    next.phase = Phase::Ready;
    package
        .commit_until(&one_file("drafts/theory.md", "new theory"), next, stage)
        .expect("commit runs");
    drop(package);
    let reopened = Package::open(&f.course, &f.id).expect("reopen P01");
    (f, reopened)
}

fn leftovers(package: &Package) -> Vec<String> {
    let mut names = Vec::new();
    let mut folders = vec![package.dir().to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).expect("list a folder") {
            let entry = entry.expect("an entry");
            let name = entry.file_name().to_string_lossy().to_string();
            if entry.path().is_dir() {
                folders.push(entry.path());
            } else if name.contains("forge-tmp") || name.starts_with("commit-") {
                names.push(name);
            }
        }
    }
    names
}

#[test]
fn crash_after_the_journal_finishes_the_commit() {
    let (_f, package) = step_once(CommitStage::JournalWritten);
    assert_eq!(package.status().step, 1);
    assert_eq!(package.status().phase, Phase::Ready);
    assert_eq!(
        package.read("drafts/theory.md").as_deref(),
        Some(&b"new theory"[..])
    );
    assert!(
        leftovers(&package).is_empty(),
        "left behind: {:?}",
        leftovers(&package)
    );
}

#[test]
fn crash_mid_renames_finishes_the_commit() {
    let (_f, package) = step_once(CommitStage::FilesRenamed);
    assert_eq!(package.status().step, 1);
    assert_eq!(
        package.read("drafts/theory.md").as_deref(),
        Some(&b"new theory"[..])
    );
    assert!(leftovers(&package).is_empty());
}

#[test]
fn crash_after_some_renames_finishes_every_file() {
    let f = fixture();
    let mut package = Package::open(&f.course, &f.id).expect("open P01");
    let next = package.state().clone();
    let writes: BTreeMap<String, Vec<u8>> = ["answers", "practical", "theory"]
        .iter()
        .map(|kind| {
            (
                format!("drafts/{kind}.md"),
                format!("new {kind}").into_bytes(),
            )
        })
        .collect();
    package
        .commit_until(&writes, next, CommitStage::FirstFileRenamed)
        .expect("commit runs");
    let moved = fs::read(package.dir().join("drafts/answers.md")).expect("the first file moved");
    assert_eq!(moved, b"new answers");
    assert!(
        !package.dir().join("drafts/theory.md").exists(),
        "the crash must leave a later file unmoved"
    );
    drop(package);
    let reopened = Package::open(&f.course, &f.id).expect("reopen P01");
    assert_eq!(reopened.status().step, 1);
    for kind in ["answers", "practical", "theory"] {
        assert_eq!(
            reopened.read(&format!("drafts/{kind}.md")),
            Some(format!("new {kind}").into_bytes()),
            "{kind} after recovery"
        );
    }
    assert!(
        leftovers(&reopened).is_empty(),
        "left behind: {:?}",
        leftovers(&reopened)
    );
}

#[test]
fn crash_after_state_deletes_the_finished_journal() {
    let (_f, package) = step_once(CommitStage::StateWritten);
    assert_eq!(package.status().step, 1);
    assert!(leftovers(&package).is_empty());
}

#[test]
fn crash_before_the_journal_reruns_the_step() {
    let (_f, package) = step_once(CommitStage::TempFilesWritten);
    assert_eq!(package.status().step, 0);
    assert_eq!(package.status().phase, Phase::Preparing);
    assert_eq!(package.read("drafts/theory.md"), None);
    assert!(
        leftovers(&package).is_empty(),
        "orphan temporary files stay: {:?}",
        leftovers(&package)
    );
}

#[test]
fn a_file_outside_the_index_is_ignored() {
    let f = fixture();
    let mut package = Package::open(&f.course, &f.id).expect("open P01");
    let next = package.state().clone();
    package
        .commit(&one_file("drafts/theory.md", "committed"), next)
        .expect("commit");
    fs::write(package.dir().join("drafts/practical.md"), "never committed").expect("plant a file");
    assert_eq!(package.read("drafts/practical.md"), None);
    fs::write(
        package.dir().join("drafts/theory.md"),
        "changed behind the index",
    )
    .expect("change a file");
    assert_eq!(
        package.read("drafts/theory.md"),
        None,
        "a file whose hash differs must not exist for readers"
    );
}

#[test]
fn opening_creates_the_folder_and_a_preparing_state() {
    let f = fixture();
    let package = Package::open(&f.course, &f.id).expect("open P01");
    assert!(package.dir().join("state.json").is_file());
    assert_eq!(package.status().phase, Phase::Preparing);
    assert!(!package.status().requested);
}

#[test]
fn an_unknown_schema_is_refused() {
    let f = fixture();
    let package = Package::open(&f.course, &f.id).expect("open P01");
    let path = package.dir().join("state.json");
    let text = fs::read_to_string(&path).expect("read state");
    fs::write(&path, text.replace("\"schema\": 1", "\"schema\": 9")).expect("change the schema");
    assert!(Package::open(&f.course, &f.id).is_err());
}

#[test]
fn a_waiting_start_request_is_taken_at_the_next_open() {
    let f = fixture();
    Package::ask(&f.course, &f.id).expect("leave a request");
    assert!(Package::asked(&f.course, &f.id));
    let package = Package::open(&f.course, &f.id).expect("open P01");
    assert!(package.status().requested);
    assert!(
        !Package::asked(&f.course, &f.id),
        "the request is taken once"
    );
}

#[test]
fn every_waiting_request_in_the_course_is_found() {
    let f = fixture();
    assert!(Package::waiting(&f.course).is_empty());
    Package::ask(&f.course, &f.id).expect("leave a request");
    assert_eq!(Package::waiting(&f.course), vec![f.id.clone()]);
}

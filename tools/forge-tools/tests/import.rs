//! Importing the repo engine's weekly folder writes a course that loads, and unchanged sources change nothing.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use course::{Course, PackageId};
use forge_tools::import::import;

/// A copy of the small weekly folder, so a test may change its sources.
fn weekly() -> testkit::TempDir {
    let dir = testkit::TempDir::new("weekly").expect("a folder");
    testkit::copy_tree(&testkit::fixtures_dir().join("repo-weekly"), dir.path())
        .expect("copy the weekly fixture");
    dir
}

fn inode(path: &Path) -> u64 {
    fs::metadata(path).expect("the path exists").ino()
}

#[test]
fn importing_twice_with_unchanged_sources_changes_nothing() {
    let weekly = weekly();
    let course = testkit::TempDir::new("course").expect("a course folder");
    assert!(
        import(
            weekly.path(),
            &weekly.path().join("templates/study_master"),
            course.path(),
            true
        )
        .expect("the first import")
    );
    let design = course.path().join("design");
    let record = fs::read(design.join("import.json")).expect("the import record");
    let plan = design.join("curriculum/W01.json");
    let (folder, written) = (
        inode(&design),
        fs::metadata(&plan)
            .expect("a plan")
            .modified()
            .expect("a time"),
    );
    assert!(
        !import(
            weekly.path(),
            &weekly.path().join("templates/study_master"),
            course.path(),
            true
        )
        .expect("the second import")
    );
    assert_eq!(inode(&design), folder, "the design folder was not replaced");
    assert_eq!(
        fs::metadata(&plan)
            .expect("a plan")
            .modified()
            .expect("a time"),
        written
    );
    assert_eq!(
        fs::read(design.join("import.json")).expect("the record"),
        record
    );
}

#[test]
fn the_imported_course_loads_with_every_part() {
    let weekly = weekly();
    let course_dir = testkit::TempDir::new("course").expect("a course folder");
    import(
        weekly.path(),
        &weekly.path().join("templates/study_master"),
        course_dir.path(),
        true,
    )
    .expect("the import");
    let course = Course::open(course_dir.path()).expect("the imported course loads");
    assert!(course.settings().proof);
    let ids: Vec<&str> = course.curriculum().iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, vec!["W01", "W05"], "in calendar order");
    let w01 = PackageId::parse(&course, "W01").expect("W01");
    let early = course.pictures(&w01);
    assert_eq!(
        early[0].theory,
        vec!["P01", "P04"],
        "from study_master's table"
    );
    assert_eq!(early[0].practical, vec!["P01"]);
    let w05 = PackageId::parse(&course, "W05").expect("W05");
    assert_eq!(
        course.pictures(&w05)[0].theory,
        vec!["P03", "P06"],
        "from the map"
    );
    assert!(
        course
            .template("answers")
            .is_some_and(|t| t.contains("Every answer in full"))
    );
    assert!(
        course
            .template("build-ship")
            .is_some_and(|t| t.contains("Round 2"))
    );
    assert!(course.tone().contains("Short sentences"));
    assert!(course.tone_lint().iter().any(|r| r.id == "em_dash"));
    assert!(course.lab().services.contains_key("postgres"));
    assert!(course.lab().services.contains_key("llama"));
}

#[test]
fn a_changed_source_replaces_the_design_folder_and_keeps_the_rest() {
    let weekly = weekly();
    let course_dir = testkit::TempDir::new("course").expect("a course folder");
    import(
        weekly.path(),
        &weekly.path().join("templates/study_master"),
        course_dir.path(),
        false,
    )
    .expect("the first import");
    let settings = course_dir.path().join("course.json");
    let edited = fs::read_to_string(&settings)
        .expect("the starter settings")
        .replace("\"hours_per_week\": 10", "\"hours_per_week\": 12");
    fs::write(&settings, &edited).expect("the learner edits the profile");
    let prior = course_dir.path().join("design/prior/W01");
    fs::create_dir_all(&prior).expect("a prior folder");
    fs::write(prior.join("theory.md"), "# W01 Theory\n").expect("prior work");

    fs::write(
        weekly.path().join("prompts/writer_rules.md"),
        "# Writer rules\n\n- One idea a sentence.\n",
    )
    .expect("change a source");
    assert!(
        import(
            weekly.path(),
            &weekly.path().join("templates/study_master"),
            course_dir.path(),
            false
        )
        .expect("the second import")
    );
    let course = Course::open(course_dir.path()).expect("the course loads");
    assert!(course.tone().contains("One idea a sentence"));
    assert_eq!(
        fs::read_to_string(&settings).expect("settings"),
        edited,
        "course.json is the learner's"
    );
    assert!(prior.join("theory.md").is_file(), "prior work stays");
    assert!(!course_dir.path().join(".design-old").exists());
    assert!(!course_dir.path().join(".import-new").exists());
}

#[test]
fn a_broken_source_stops_the_import_and_changes_nothing() {
    let weekly = weekly();
    let course_dir = testkit::TempDir::new("course").expect("a course folder");
    import(
        weekly.path(),
        &weekly.path().join("templates/study_master"),
        course_dir.path(),
        false,
    )
    .expect("the first import");
    let design = course_dir.path().join("design");
    let folder = inode(&design);
    fs::write(weekly.path().join("state/plans/W05.json"), "{ not json").expect("break a plan");
    assert!(
        import(
            weekly.path(),
            &weekly.path().join("templates/study_master"),
            course_dir.path(),
            false
        )
        .is_err()
    );
    assert_eq!(inode(&design), folder, "the old design folder stays");
    Course::open(course_dir.path()).expect("the course still loads");
}

/// The import's error for a weekly folder after a change to one of its sources.
fn import_error(change: impl Fn(&Path)) -> String {
    let weekly = weekly();
    change(weekly.path());
    let course_dir = testkit::TempDir::new("course").expect("a course folder");
    let study_master = weekly.path().join("templates/study_master");
    match import(weekly.path(), &study_master, course_dir.path(), false) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("the import went ahead"),
    }
}

/// Replaces one text in a source file.
fn edit(path: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(path).expect("read the source");
    assert!(text.contains(from), "{from:?} is in {}", path.display());
    fs::write(path, text.replacen(from, to, 1)).expect("write the source");
}

#[test]
fn a_plan_id_that_escapes_the_course_is_refused() {
    let error = import_error(|weekly| {
        edit(
            &weekly.join("state/plans/W05.json"),
            "\"id\": \"W05\"",
            "\"id\": \"../../escaped\"",
        );
    });
    assert!(error.contains("../../escaped"), "{error}");
}

#[test]
fn a_bad_picture_row_or_name_stops_the_import_with_its_line() {
    let error = import_error(|weekly| {
        edit(
            &weekly.join("pictures/map.md"),
            "| P03 Time lanes |\n",
            "| P03 Time lanes | extra |\n",
        );
    });
    assert!(error.contains("pictures/map.md line"), "{error}");
    let error = import_error(|weekly| {
        edit(
            &weekly.join("templates/study_master/pictures.md"),
            "| Names and objects + Resource boxes |",
            "| Names and objects + Lost picture |",
        );
    });
    assert!(
        error.contains("Lost picture") && error.contains("line"),
        "{error}"
    );
}

#[test]
fn an_import_cut_short_between_its_renames_is_recovered() {
    let weekly = weekly();
    let study_master = weekly.path().join("templates/study_master");
    let course_dir = testkit::TempDir::new("course").expect("a course folder");
    import(weekly.path(), &study_master, course_dir.path(), false).expect("the first import");
    let design = course_dir.path().join("design");
    fs::write(design.join("prior-marker.txt"), "kept").expect("mark the old folder");
    fs::rename(&design, course_dir.path().join(".design-old"))
        .expect("a crash after the first rename");
    edit(
        &weekly.path().join("prompts/writer_rules.md"),
        "",
        "Changed.\n",
    );
    import(weekly.path(), &study_master, course_dir.path(), false)
        .expect("the import after the crash");
    assert!(!course_dir.path().join(".design-old").exists());
    Course::open(course_dir.path()).expect("the course loads");

    fs::rename(&design, course_dir.path().join(".design-old")).expect("another crash");
    import_error_kept(weekly.path(), &study_master, course_dir.path());
}

/// A failing import after a crash still leaves the old design folder in place.
fn import_error_kept(weekly: &Path, study_master: &Path, course: &Path) {
    fs::write(weekly.join("state/plans/W05.json"), "{ not json").expect("break a plan");
    assert!(import(weekly, study_master, course, false).is_err());
    assert!(course.join("design").is_dir(), "the old folder is back");
    Course::open(course).expect("the course still loads");
}

#[test]
fn a_short_early_picture_row_stops_the_import_with_its_line() {
    let error = import_error(|weekly| {
        let path = weekly.join("templates/study_master/pictures.md");
        let text = fs::read_to_string(&path).expect("read the table");
        let row = text
            .lines()
            .find(|l| l.starts_with("| W01.1 |"))
            .expect("a W01 topic row")
            .to_string();
        fs::write(
            &path,
            text.replace(&row, "| W01.1 | Everything Is an Object |"),
        )
        .expect("cut the row");
    });
    assert!(
        error.contains("line") && error.contains("topic row"),
        "{error}"
    );
}

#[test]
fn a_link_in_the_courses_prior_work_stops_a_reimport() {
    let weekly = weekly();
    let study_master = weekly.path().join("templates/study_master");
    let course_dir = testkit::TempDir::new("course").expect("a course folder");
    import(weekly.path(), &study_master, course_dir.path(), false).expect("the first import");
    let prior = course_dir.path().join("design/prior");
    fs::create_dir_all(prior.join("W05")).expect("a W05 folder");
    fs::write(prior.join("W05/theory.md"), "# W05\n").expect("W05's theory");
    std::os::unix::fs::symlink(prior.join("W05"), prior.join("W01")).expect("link W01 to W05");
    edit(
        &weekly.path().join("prompts/writer_rules.md"),
        "",
        "Changed.\n",
    );
    let error = import(weekly.path(), &study_master, course_dir.path(), false)
        .expect_err("a link in prior work");
    assert!(error.to_string().contains("link"), "{error}");
}

#[test]
fn a_linked_prior_folder_stops_a_reimport() {
    let weekly = weekly();
    let study_master = weekly.path().join("templates/study_master");
    let course_dir = testkit::TempDir::new("course").expect("a course folder");
    import(weekly.path(), &study_master, course_dir.path(), false).expect("the first import");
    let outside = testkit::TempDir::new("outside").expect("an outside folder");
    fs::create_dir_all(outside.path().join("W05")).expect("a W05 folder");
    fs::write(outside.path().join("W05/theory.md"), "# W05\n").expect("W05's theory");
    let prior = course_dir.path().join("design/prior");
    let _none = fs::remove_dir_all(&prior);
    std::os::unix::fs::symlink(outside.path(), &prior).expect("link the prior folder");
    edit(
        &weekly.path().join("prompts/writer_rules.md"),
        "",
        "Changed.\n",
    );
    let error = import(weekly.path(), &study_master, course_dir.path(), false)
        .expect_err("a linked prior folder");
    assert!(error.to_string().contains("link"), "{error}");
}

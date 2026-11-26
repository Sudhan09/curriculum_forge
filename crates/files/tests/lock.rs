//! Two processes and one course lock: the second is refused and told who holds it.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use files::{CourseLock, FilesError};

#[test]
fn child_holds_the_lock() {
    let Ok(course) = std::env::var("FILES_CHILD_COURSE") else {
        return;
    };
    let course = PathBuf::from(course);
    let _lock = CourseLock::take(&course).expect("take the free lock");
    fs::write(course.join("held"), b"").expect("mark the lock as held");
    thread::sleep(Duration::from_secs(60));
}

#[test]
fn a_second_process_is_refused_with_the_holders_process_id() {
    let course = std::env::temp_dir().join(format!("files-lock-{}", std::process::id()));
    let _cleared = fs::remove_dir_all(&course);
    fs::create_dir_all(&course).expect("make a course folder");
    let mut child = Command::new(std::env::current_exe().expect("this test's own program"))
        .args(["--exact", "child_holds_the_lock", "--test-threads=1"])
        .env("FILES_CHILD_COURSE", &course)
        .spawn()
        .expect("start the holder");
    let started = Instant::now();
    while !course.join("held").exists() {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the holder never took the lock"
        );
        thread::sleep(Duration::from_millis(5));
    }
    match CourseLock::take(&course) {
        Err(FilesError::Locked { holder }) => assert_eq!(holder, Some(child.id())),
        other => panic!("a held lock was not refused: {other:?}"),
    }
    child.kill().expect("stop the holder");
    let _waited = child.wait();
    let lock = CourseLock::take(&course).expect("the lock is free once its holder ends");
    drop(lock);
    let _again = CourseLock::take(&course).expect("a dropped lock can be taken again");
    let _cleaned = fs::remove_dir_all(&course);
}

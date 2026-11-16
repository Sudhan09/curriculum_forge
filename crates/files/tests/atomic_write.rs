//! A write killed mid-way leaves the old file or the whole new one, never half.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

const NEW_SIZE: usize = 128 * 1024 * 1024;

fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("files-{name}-{}", std::process::id()));
    let _cleared = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("make a scratch folder");
    folder
}

/// Whether the writer's temporary file exists and has some bytes, so a kill lands mid-write.
fn temp_has_bytes(folder: &Path) -> bool {
    fs::read_dir(folder).is_ok_and(|entries| {
        entries.flatten().any(|e| {
            e.file_name().to_string_lossy().contains(".tmp-")
                && e.metadata().is_ok_and(|m| m.len() > 0)
        })
    })
}

#[test]
fn child_writes_a_large_file() {
    let Ok(target) = std::env::var("FILES_CHILD_TARGET") else {
        return;
    };
    files::write_atomic(&PathBuf::from(target), &vec![b'n'; NEW_SIZE]).expect("write the new file");
}

#[test]
fn atomic_write_killed_midway_leaves_the_old_file() {
    let folder = scratch("killed");
    let target = folder.join("state.json");
    files::write_atomic(&target, b"old").expect("write the old file");
    let mut child = Command::new(std::env::current_exe().expect("this test's own program"))
        .args(["--exact", "child_writes_a_large_file", "--test-threads=1"])
        .env("FILES_CHILD_TARGET", &target)
        .spawn()
        .expect("start the writer");
    let started = Instant::now();
    let mut finished = None;
    while !temp_has_bytes(&folder) && finished.is_none() {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the writer never started writing"
        );
        thread::sleep(Duration::from_millis(1));
        finished = child.try_wait().expect("the writer's state");
    }
    if let Some(status) = finished {
        assert!(status.success(), "the writer failed on its own: {status}");
        let bytes = fs::read(&target).expect("the new file");
        assert_eq!(
            bytes.len(),
            NEW_SIZE,
            "a writer that finished left the whole new file"
        );
    }
    let _killed = child.kill();
    let _waited = child.wait();
    let bytes = fs::read(&target).expect("the file is still there");
    assert!(
        bytes == b"old" || (bytes.len() == NEW_SIZE && bytes.iter().all(|b| *b == b'n')),
        "a killed write left {} bytes that are neither the old file nor the new one",
        bytes.len()
    );
    let _cleaned = fs::remove_dir_all(&folder);
}

#[test]
fn a_finished_write_replaces_the_file_and_leaves_no_temporary_file() {
    let folder = scratch("finished");
    let target = folder.join("state.json");
    files::write_atomic(&target, b"old").expect("write the old file");
    files::write_atomic(&target, b"new").expect("write the new file");
    assert_eq!(fs::read(&target).expect("read it back"), b"new");
    let names: Vec<_> = fs::read_dir(&folder)
        .expect("list the folder")
        .map(|e| e.expect("an entry").file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("state.json")]);
    let _cleaned = fs::remove_dir_all(&folder);
}

#[test]
fn hash_file_matches_the_hash_of_its_bytes() {
    let folder = scratch("hash");
    let target = folder.join("doc.md");
    fs::write(&target, b"abc").expect("write a file");
    assert_eq!(
        files::hash_file(&target).expect("hash it"),
        files::FileHash::of(b"abc")
    );
    let _cleaned = fs::remove_dir_all(&folder);
}

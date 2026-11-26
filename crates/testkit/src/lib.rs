//! Fakes and fixture courses, used only by tests.

mod clock;
mod desk;
mod lab;

pub use clock::FakeClock;
pub use desk::{FakeDesk, Reply, canned};
pub use lab::{FakeLab, FakeLinks};

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The folder that holds the fixture courses and the canned replies.
pub fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// Copies a folder and everything inside it.
pub fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// A temporary folder deleted when dropped.
#[derive(Debug)]
pub struct TempDir(PathBuf);

static COUNTER: AtomicU64 = AtomicU64::new(0);

impl TempDir {
    /// Makes a new empty folder under the system's temporary folder.
    pub fn new(label: &str) -> io::Result<TempDir> {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("forge-{label}-{}-{n}", std::process::id()));
        let _cleared = fs::remove_dir_all(&path);
        fs::create_dir_all(&path)?;
        Ok(TempDir(path))
    }

    /// The folder's path.
    pub fn path(&self) -> &Path {
        &self.0
    }
}

/// Makes every folder under a path writable again, as a job's locked input folders must be before deletion.
fn unlock_folders(root: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if !fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
            continue;
        }
        let _unlocked = fs::set_permissions(&dir, fs::Permissions::from_mode(0o755));
        stack.extend(
            fs::read_dir(&dir)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path()),
        );
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        unlock_folders(&self.0);
        let _removed = fs::remove_dir_all(&self.0);
    }
}

/// A copy of a fixture course in a temporary folder, so a test may change it.
pub fn fixture_course(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    copy_tree(&fixtures_dir().join(name), dir.path())?;
    Ok(dir)
}

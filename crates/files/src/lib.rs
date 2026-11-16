//! Writes files atomically, takes the course lock and hashes files.

use std::fmt;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use sha2::{Digest, Sha256};

/// The lock file's name inside a course folder.
pub const LOCK_FILE: &str = ".forge.lock";

/// Why a file operation failed.
#[derive(Debug)]
pub enum FilesError {
    /// A read or write failed for a reason other than space.
    Io { path: PathBuf, source: io::Error },
    /// A write failed because the disk is full.
    DiskFull { path: PathBuf },
    /// Another process holds the course lock; its process id, when the lock file names one.
    Locked { holder: Option<u32> },
}

impl fmt::Display for FilesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FilesError::Io { path, source } => write!(f, "can't use {}: {source}", path.display()),
            FilesError::DiskFull { path } => {
                write!(f, "the disk is full while writing {}", path.display())
            }
            FilesError::Locked { holder: Some(pid) } => {
                write!(f, "another forge job (process {pid}) holds the course")
            }
            FilesError::Locked { holder: None } => write!(f, "another forge job holds the course"),
        }
    }
}

impl std::error::Error for FilesError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FilesError::Io { source, .. } => Some(source),
            FilesError::DiskFull { .. } | FilesError::Locked { .. } => None,
        }
    }
}

fn io_error(path: &Path, source: io::Error) -> FilesError {
    if source.kind() == io::ErrorKind::StorageFull {
        FilesError::DiskFull {
            path: path.to_path_buf(),
        }
    } else {
        FilesError::Io {
            path: path.to_path_buf(),
            source,
        }
    }
}

/// SHA-256 of a file's bytes, as 64 lowercase hex characters.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileHash(String);

impl FileHash {
    /// The hash of some bytes.
    pub fn of(bytes: &[u8]) -> FileHash {
        FileHash(hex(&Sha256::digest(bytes)))
    }

    /// The 64 lowercase hex characters.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for FileHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Hashes bytes already in memory, the same way hash_file hashes a file.
pub fn hash_bytes(bytes: &[u8]) -> FileHash {
    FileHash(hex(&Sha256::digest(bytes)))
}

/// Hashes a file's bytes without loading the whole file at once.
pub fn hash_file(path: &Path) -> Result<FileHash, FilesError> {
    let mut file = File::open(path).map_err(|e| io_error(path, e))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|e| io_error(path, e))?;
        if read == 0 {
            break;
        }
        hasher.update(buffer.get(..read).unwrap_or_default());
    }
    Ok(FileHash(hex(&hasher.finalize())))
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Writes bytes so readers see the old file or the new one, never half of either.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), FilesError> {
    let folder = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path.file_name().ok_or_else(|| {
        io_error(
            path,
            io::Error::new(io::ErrorKind::InvalidInput, "the path names no file"),
        )
    })?;
    let temp = folder.join(format!(
        ".{}.tmp-{}-{}",
        name.to_string_lossy(),
        std::process::id(),
        TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let written = (|| {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()
    })();
    if let Err(e) = written {
        let _removed = fs::remove_file(&temp);
        return Err(io_error(path, e));
    }
    if let Err(e) = fs::rename(&temp, path) {
        let _removed = fs::remove_file(&temp);
        return Err(io_error(path, e));
    }
    File::open(folder)
        .and_then(|dir| dir.sync_all())
        .map_err(|e| io_error(folder, e))
}

/// The course lock: one forge job per course, released when dropped.
#[derive(Debug)]
pub struct CourseLock {
    file: File,
}

impl CourseLock {
    /// Takes the course's lock, or names the process that holds it.
    pub fn take(course: &Path) -> Result<CourseLock, FilesError> {
        let path = course.join(LOCK_FILE);
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .map_err(|e| io_error(&path, e))?;
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                let mut holder = String::new();
                let _read = file.read_to_string(&mut holder);
                return Err(FilesError::Locked {
                    holder: holder.trim().parse().ok(),
                });
            }
            Err(TryLockError::Error(e)) => return Err(io_error(&path, e)),
        }
        let named = file
            .set_len(0)
            .and_then(|()| file.write_all(std::process::id().to_string().as_bytes()))
            .and_then(|()| file.sync_all());
        named.map_err(|e| io_error(&path, e))?;
        Ok(CourseLock { file })
    }
}

impl Drop for CourseLock {
    fn drop(&mut self) {
        let _unlocked = self.file.unlock();
    }
}

#[cfg(test)]
mod tests {
    use super::FileHash;

    #[test]
    fn hash_of_abc_is_the_known_sha256() {
        assert_eq!(
            FileHash::of(b"abc").as_str(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}

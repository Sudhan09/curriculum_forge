//! A job's staging folder in the desk folder: read-only input copies, an out/ folder, the brief and the manifest.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{AgentError, AgentRequest, JobTicket, io_error};

/// Every file a helper may read, with its hash and where it came from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputManifest {
    pub schema: u32,
    pub job_id: String,
    pub files: Vec<ManifestEntry>,
}

/// One input file in the manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestEntry {
    pub path: String,
    pub hash: String,
    pub source: String,
}

pub(crate) fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), AgentError> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| io_error(folder, e))?;
    }
    fs::write(path, bytes).map_err(|e| io_error(path, e))
}

fn brief(request: &AgentRequest, job_id: &str) -> String {
    format!(
        "Job {job_id}\nRole: {role}\n\n{instructions}\n\nRead only the files in inputs/. Write your files under out/, \
at their package paths (for example out/drafts/theory.md), and write nothing anywhere else.\n\
Reply with one JSON object: {{\"files\": [the package paths you wrote under out/]}}, plus any fields your role asks for.\n",
        role = request.job.role(),
        instructions = request.instructions
    )
}

/// Makes the job's staging folder, writes its brief and manifest, and returns the ticket to post.
pub(crate) fn prepare(
    desk: &Path,
    request: &AgentRequest,
    job_id: &str,
    now_unix: u64,
) -> Result<JobTicket, AgentError> {
    let folder = desk.join(job_id);
    if folder.exists() {
        fs::remove_dir_all(&folder).map_err(|e| io_error(&folder, e))?;
    }
    fs::create_dir_all(folder.join("out")).map_err(|e| io_error(&folder, e))?;
    let mut entries = Vec::new();
    for (path, bytes) in &request.inputs {
        let target = folder.join("inputs").join(path);
        write(&target, bytes)?;
        let mut permissions = fs::metadata(&target)
            .map_err(|e| io_error(&target, e))?
            .permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&target, permissions).map_err(|e| io_error(&target, e))?;
        entries.push(ManifestEntry {
            path: path.clone(),
            hash: hash(bytes),
            source: "package".to_string(),
        });
    }
    let manifest = InputManifest {
        schema: 1,
        job_id: job_id.to_string(),
        files: entries,
    };
    let manifest_text = serde_json::to_vec_pretty(&manifest).map_err(|e| io_error(&folder, e))?;
    write(&folder.join("manifest.json"), &manifest_text)?;
    let brief_path = folder.join("brief.md");
    write(&brief_path, brief(request, job_id).as_bytes())?;
    Ok(JobTicket {
        job_id: job_id.to_string(),
        package: request.package.clone(),
        role: request.job.role(),
        staging_folder: folder,
        brief_path,
        reply_schema_path: None,
        continue_helper: None,
        posted_unix: now_unix,
    })
}

/// Deletes a staging folder, read-only inputs included.
pub(crate) fn remove(folder: &Path) {
    let inputs = folder.join("inputs");
    let mut stack = vec![inputs];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(metadata) = fs::metadata(&path) {
                let mut permissions = metadata.permissions();
                #[allow(
                    clippy::permissions_set_readonly_false,
                    reason = "only to delete our own staging copy"
                )]
                permissions.set_readonly(false);
                let _unlocked = fs::set_permissions(&path, permissions);
            }
        }
    }
    let _removed = fs::remove_dir_all(folder);
}

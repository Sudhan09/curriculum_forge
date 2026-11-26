//! A job's staging folder in the desk folder: read-only input copies, an out/ folder, the brief and the manifest.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{AgentError, AgentJob, AgentRequest, JobTicket, io_error};

/// Every file a helper may read, with its hash and where it came from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputManifest {
    pub schema: u32,
    pub job_id: String,
    pub files: Vec<ManifestEntry>,
    /// In a proof course, the leak scan these inputs passed before the job was posted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leak_scan: Option<LeakScan>,
}

/// A passed leak scan: the week whose accepted text the inputs were held against, and how many sentences it held.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeakScan {
    pub week: String,
    pub sentences: usize,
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

/// The input that lists what an earlier hand-in failed, given when work comes back to its writer.
pub const FAILURES: &str = "failures.json";

/// The input that tells a writer why an earlier order got stuck on its part, given in the order that rewrites it.
pub const REWRITE: &str = "rewrite.json";

/// How every job hands in: files under out/, and a reply that fits the schema beside the brief.
const HAND_IN: &str = "## How to hand in

Write your files under out/, at their package paths (for example out/drafts/theory.md), and write nothing \
anywhere else. Never run the code, install anything or use the network: forge runs and records the code in its own lab \
after you hand in. Read the inputs you need in few commands, each small enough that its output comes back whole: a \
tool cuts long output short and says so, and what it cut you haven't read, so read that part in smaller pieces. Never \
read the same text twice. A small script of your own runs with python3. Then reply with one JSON object that fits reply.schema.json in this folder. Its `files` list package \
paths, without out/: out/drafts/theory.md is listed as drafts/theory.md. A reply that doesn't fit is refused once \
with the reason; fix it and hand it in again.
";

/// The whole brief: the job's id and role, its instructions, its own inputs, its limits and how to hand in.
pub(crate) fn brief(request: &AgentRequest, job_id: &str) -> Result<String, AgentError> {
    let role = request.job.role();
    let body = request.job.brief().ok_or_else(|| AgentError::Io {
        path: format!("briefs/{role}.md").into(),
        reason: "no brief for this job".to_string(),
    })?;
    let mut text = format!(
        "Job {job_id}\nRole: {role}\n\n{}\n\n## Your inputs\n\n",
        body.trim_end()
    );
    text.push_str("Read only these files. They are read-only copies in inputs/.\n\n");
    if request.inputs.is_empty() {
        text.push_str("- None.\n");
    }
    for path in request.inputs.keys() {
        text.push_str(&format!("- inputs/{path}\n"));
    }
    if !request.rules.is_empty() {
        let judges = matches!(request.job, AgentJob::Review | AgentJob::Close);
        text.push_str(if judges {
            "\n## Rules the checks don't judge yet\n\nJudge each of these too. A break is a finding whose `rule` is the \
rule's name.\n\n"
        } else {
            "\n## The rules your work is held to\n\nForge's checks and the Reviewer judge your work by each of these, so \
follow them as you write.\n\n"
        });
        for (name, rule) in &request.rules {
            text.push_str(&format!("- {name}: {rule}\n"));
        }
    }
    if request.inputs.contains_key(REWRITE) {
        text.push_str(&format!(
            "\n## Write it new\n\nAn earlier order got stuck on this part, so this order writes it again from scratch. \
inputs/{REWRITE} says why: the conditions three repairs could not close and, for the code, the runs that failed. Write \
the whole part new so that none of those problems comes back.\n"
        ));
    }
    if request.inputs.contains_key(FAILURES) {
        text.push_str(&format!(
            "\n## Fix your earlier hand-in\n\nYour earlier work came back. It is in inputs/ at its package paths, and \
inputs/{FAILURES} lists what failed. Fix every failure, keep the rest as it is, and hand in all of it again.\n"
        ));
    }
    let writes_answers = matches!(
        request.job,
        AgentJob::WriteDocument("answers") | AgentJob::Repair | AgentJob::Coach | AgentJob::Tailor
    );
    if writes_answers || matches!(request.job, AgentJob::WriteDocument(_)) {
        text.push_str("\n## Limits\n\n");
        for (kind, lines) in &request.line_targets {
            text.push_str(&format!(
                "- The {kind} document has at most {lines} lines of text; blank lines don't count. Shorter is fine: \
end it when its content is done, and never pad it toward the number.\n"
            ));
        }
        if writes_answers && !request.line_targets.contains_key("answers") {
            text.push_str(
                "- The answers document has no line limit: it holds every answer, and nothing added to fill it out.\n",
            );
        }
        let (fewest, most) = course::OPENING_WORDS;
        text.push_str(&format!(
            "- A sentence has at most {} words. A Theory concept, its question included, has at most {} words; \
there is no minimum. A Practical paragraph has at most {} words, and a Round 1 part's opening has {fewest} to {most}. \
Code, output, tables, diagrams, headings, bullet items and short instructions don't count.\n",
            course::SENTENCE_WORDS,
            course::CONCEPT_WORDS,
            course::PARAGRAPH_WORDS,
        ));
        text.push_str(
            "- Count once: when the document is whole, check these limits with one command, fix what it shows in one \
edit, and hand in. Forge counts again after you hand in and sends back exactly what still fails.\n",
        );
    }
    text.push('\n');
    text.push_str(HAND_IN);
    Ok(text)
}

/// The ticket a job with this id has, whether or not its staging folder exists yet.
pub(crate) fn ticket(
    desk: &Path,
    request: &AgentRequest,
    job_id: &str,
    now_unix: u64,
) -> JobTicket {
    let folder = desk.join(job_id);
    JobTicket {
        job_id: job_id.to_string(),
        package: request.package.clone(),
        role: request.job.role(),
        brief_path: folder.join("brief.md"),
        reply_schema_path: Some(folder.join("reply.schema.json")),
        continue_helper: request.continue_helper.clone(),
        staging_folder: folder,
        posted_unix: now_unix,
    }
}

/// Makes the job's staging folder, writes its brief and manifest, and returns the ticket to post.
pub(crate) fn prepare(
    desk: &Path,
    request: &AgentRequest,
    job_id: &str,
    now_unix: u64,
    leak_scan: Option<&LeakScan>,
) -> Result<JobTicket, AgentError> {
    let folder = desk.join(job_id);
    if folder.exists() {
        remove(&folder);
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
    set_folders_writable(&folder.join("inputs"), false)?;
    let manifest = InputManifest {
        schema: 1,
        job_id: job_id.to_string(),
        files: entries,
        leak_scan: leak_scan.cloned(),
    };
    let manifest_text = serde_json::to_vec_pretty(&manifest).map_err(|e| io_error(&folder, e))?;
    write(&folder.join("manifest.json"), &manifest_text)?;
    let brief_path = folder.join("brief.md");
    write(&brief_path, brief(request, job_id)?.as_bytes())?;
    let schema_path = folder.join("reply.schema.json");
    write(
        &schema_path,
        crate::reply::schema_json(request.job).as_bytes(),
    )?;
    Ok(ticket(desk, request, job_id, now_unix))
}

/// Locks or unlocks the inputs folder and every folder in it, so a helper's tools can leave no file there.
fn set_folders_writable(inputs: &Path, writable: bool) -> Result<(), AgentError> {
    use std::os::unix::fs::PermissionsExt;
    let mode = if writable { 0o755 } else { 0o555 };
    let mut stack = vec![inputs.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if !fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
            continue;
        }
        fs::set_permissions(&dir, fs::Permissions::from_mode(mode))
            .map_err(|e| io_error(&dir, e))?;
        stack.extend(
            fs::read_dir(&dir)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path()),
        );
    }
    Ok(())
}

/// Deletes a staging folder, read-only inputs included.
pub(crate) fn remove(folder: &Path) {
    let inputs = folder.join("inputs");
    let _unlocked = set_folders_writable(&inputs, true);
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

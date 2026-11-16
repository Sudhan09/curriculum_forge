//! FakeDesk: answers every agent job at once with the fixture's canned reply for its role.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Mutex;

use agents::{AgentError, JobDesk, JobState, JobTicket};
use serde_json::Value;

/// A job desk that needs no window; it records every ticket posted to it.
#[derive(Debug, Default)]
pub struct FakeDesk {
    pub posted: Mutex<Vec<JobTicket>>,
}

fn files_under(root: &Path, folder: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_under(root, &path, out);
        } else if let (Ok(bytes), Ok(relative)) = (fs::read(&path), path.strip_prefix(root)) {
            out.insert(relative.to_string_lossy().replace('\\', "/"), bytes);
        }
    }
}

/// The canned reply and output files for a role, from fixtures/replies/ROLE.
pub fn canned(role: &str) -> (Value, BTreeMap<String, Vec<u8>>) {
    let folder = crate::fixtures_dir().join("replies").join(role);
    let reply = fs::read(folder.join("reply.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or(Value::Null);
    let mut files = BTreeMap::new();
    let out = folder.join("files/out");
    files_under(&out, &out, &mut files);
    (reply, files)
}

impl JobDesk for FakeDesk {
    fn post(&self, ticket: &JobTicket) -> Result<(), AgentError> {
        if let Ok(mut posted) = self.posted.lock() {
            posted.push(ticket.clone());
        }
        Ok(())
    }

    fn poll(&self, ticket: &JobTicket) -> Result<JobState, AgentError> {
        let (reply, files) = canned(&ticket.role);
        Ok(JobState::Replied { reply, files })
    }

    fn close(&self, _ticket: &JobTicket, _why: &str) -> Result<JobState, AgentError> {
        Ok(JobState::Closed)
    }
}

//! FakeDesk: answers every agent job at once, with a scripted reply for its role or else the fixture's canned one.

use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use agents::{AgentError, JobDesk, JobState, JobTicket};
use serde_json::Value;

/// One reply a fake helper hands in: the reply object and the files under out/.
pub type Reply = (Value, BTreeMap<String, Vec<u8>>);

/// A job desk that needs no window; clones share its posted tickets and its script.
#[derive(Clone, Debug, Default)]
pub struct FakeDesk {
    pub posted: Arc<Mutex<Vec<JobTicket>>>,
    script: Arc<Mutex<BTreeMap<String, VecDeque<Reply>>>>,
    answered: Arc<Mutex<BTreeMap<String, Reply>>>,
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
pub fn canned(role: &str) -> Reply {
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

impl FakeDesk {
    /// Queues a reply for the next job of this role; a role with nothing queued gets its canned reply.
    pub fn then(&self, role: &str, reply: Value, files: BTreeMap<String, Vec<u8>>) -> &FakeDesk {
        if let Ok(mut script) = self.script.lock() {
            script
                .entry(role.to_string())
                .or_default()
                .push_back((reply, files));
        }
        self
    }

    /// The roles of every job posted so far, in order.
    pub fn roles(&self) -> Vec<String> {
        self.posted
            .lock()
            .map(|posted| posted.iter().map(|t| t.role.clone()).collect())
            .unwrap_or_default()
    }

    fn reply_for(&self, ticket: &JobTicket) -> Reply {
        let Ok(mut answered) = self.answered.lock() else {
            return canned(&ticket.role);
        };
        if let Some(reply) = answered.get(&ticket.job_id) {
            return reply.clone();
        }
        let scripted = self
            .script
            .lock()
            .ok()
            .and_then(|mut script| script.get_mut(&ticket.role)?.pop_front());
        let reply = scripted.unwrap_or_else(|| canned(&ticket.role));
        answered.insert(ticket.job_id.clone(), reply.clone());
        reply
    }
}

impl JobDesk for FakeDesk {
    fn post(&self, ticket: &JobTicket) -> Result<(), AgentError> {
        if let Ok(mut posted) = self.posted.lock() {
            posted.push(ticket.clone());
        }
        Ok(())
    }

    fn poll(&self, ticket: &JobTicket) -> Result<JobState, AgentError> {
        let (reply, files) = self.reply_for(ticket);
        Ok(JobState::Replied { reply, files })
    }

    fn close(&self, _ticket: &JobTicket, _why: &str) -> Result<JobState, AgentError> {
        Ok(JobState::Closed)
    }
}

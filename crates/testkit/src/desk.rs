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
    delays: Arc<Mutex<BTreeMap<String, VecDeque<VecDeque<JobState>>>>>,
    pending: Arc<Mutex<BTreeMap<String, VecDeque<JobState>>>>,
    post_errors: Arc<Mutex<VecDeque<AgentError>>>,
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

    /// Makes the next job of this role show these states, in order, before its reply.
    pub fn delay(&self, role: &str, states: Vec<JobState>) -> &FakeDesk {
        if let Ok(mut delays) = self.delays.lock() {
            delays
                .entry(role.to_string())
                .or_default()
                .push_back(states.into());
        }
        self
    }

    /// Makes the next post fail with this error, as a leak scan or a missing private folder would.
    pub fn fail_next_post(&self, error: AgentError) -> &FakeDesk {
        if let Ok(mut errors) = self.post_errors.lock() {
            errors.push_back(error);
        }
        self
    }

    /// The job ids of every job posted so far, in order.
    pub fn job_ids(&self) -> Vec<String> {
        self.posted
            .lock()
            .map(|posted| posted.iter().map(|t| t.job_id.clone()).collect())
            .unwrap_or_default()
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
        if let Some(error) = self.post_errors.lock().ok().and_then(|mut e| e.pop_front()) {
            return Err(error);
        }
        if let Ok(mut posted) = self.posted.lock() {
            posted.push(ticket.clone());
        }
        let states = self
            .delays
            .lock()
            .ok()
            .and_then(|mut delays| delays.get_mut(&ticket.role)?.pop_front())
            .unwrap_or_default();
        if let Ok(mut pending) = self.pending.lock() {
            pending.insert(ticket.job_id.clone(), states);
        }
        Ok(())
    }

    fn poll(&self, ticket: &JobTicket) -> Result<JobState, AgentError> {
        let delayed = self
            .pending
            .lock()
            .ok()
            .and_then(|mut pending| pending.get_mut(&ticket.job_id)?.pop_front());
        if let Some(state) = delayed {
            return Ok(state);
        }
        let (reply, files) = self.reply_for(ticket);
        Ok(JobState::Replied { reply, files })
    }

    fn close(&self, ticket: &JobTicket, _why: &str) -> Result<JobState, AgentError> {
        if let Ok(mut pending) = self.pending.lock() {
            pending.insert(ticket.job_id.clone(), VecDeque::from([JobState::Closed]));
        }
        Ok(JobState::Closed)
    }
}

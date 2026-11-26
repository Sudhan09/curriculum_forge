//! FakeClock: a clock that starts at a fixed time and moves only when something sleeps.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use engine::Clock;

/// A clock for tests: sleeping moves time forward at once instead of waiting.
#[derive(Debug)]
pub struct FakeClock {
    now: AtomicU64,
}

impl FakeClock {
    /// A clock that starts at the given Unix time.
    pub fn at(unix: u64) -> FakeClock {
        FakeClock {
            now: AtomicU64::new(unix),
        }
    }
}

impl Clock for FakeClock {
    fn now_unix(&self) -> u64 {
        self.now.load(Ordering::SeqCst)
    }

    fn sleep(&self, duration: Duration) {
        self.now
            .fetch_add(duration.as_secs().max(1), Ordering::SeqCst);
    }
}

//! Append-only fusion event log for replay.

use crate::contracts::WorldEvent;

/// Append-only fusion event log for replay.
pub trait EventLog {
    fn append(&mut self, event: &WorldEvent);
}

/// In-memory [`EventLog`] (deterministic replay in tests).
#[derive(Debug, Clone, Default)]
pub struct VecEventLog {
    pub entries: Vec<WorldEvent>,
}

impl EventLog for VecEventLog {
    fn append(&mut self, event: &WorldEvent) {
        self.entries.push(event.clone());
    }
}

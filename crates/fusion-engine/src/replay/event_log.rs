//! Persistent event / hypothesis log (stub).

use crate::contracts::WorldEvent;

/// Append-only fusion event log for replay.
pub trait EventLog {
    fn append(&mut self, _event: &WorldEvent);
}

//! Canonical track lifecycle state for snapshots and downstream consumers.

use serde::{Deserialize, Serialize};

/// Lifecycle of a canonical (or local) track for typed egress.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackLifecycleState {
    Tentative,
    Confirmed,
    Coasting,
    Occluded,
    Dormant,
    Dropped,
    Merged,
    Split,
}

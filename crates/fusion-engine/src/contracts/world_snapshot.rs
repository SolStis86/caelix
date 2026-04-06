//! Egress contract: [`WorldSnapshot`].

use super::track_lifecycle::TrackLifecycleState;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// Summary row for an active canonical track in a snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalTrackSummary {
    pub canonical_track_id: String,
    pub lifecycle_state: TrackLifecycleState,
    pub confidence: f32,
    #[serde(default)]
    pub local_track_ids: Vec<String>,
    /// Merge/split parents for replay (optional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lineage_parent_ids: Option<Vec<String>>,
}

/// Full world snapshot for operators and replay checkpoints.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSnapshot {
    #[serde(default = "default_schema_version")]
    pub schema_version: String,
    #[serde(with = "time::serde::rfc3339")]
    pub snapshot_timestamp: OffsetDateTime,
    pub site_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sector_id: Option<String>,
    #[serde(default)]
    pub active_tracks: Vec<CanonicalTrackSummary>,
    pub sequence: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replay_reference: Option<String>,
}

fn default_schema_version() -> String {
    "world-snapshot-v1.0".to_string()
}

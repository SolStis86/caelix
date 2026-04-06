//! Egress contract: [`WorldEvent`].

use super::rationale_code::RationaleCode;
use super::review_mode::ReviewMode;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// Canonical lifecycle / operator-facing event kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorldEventKind {
    TrackCreated,
    TrackUpdated,
    TrackConfirmed,
    TrackCoasting,
    TrackOccluded,
    TrackDormant,
    TrackReacquired,
    TrackMerged,
    TrackSplit,
    TrackDropped,
    OperatorReviewRequested,
}

/// Emitted when canonical track state changes in a downstream-visible way.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldEvent {
    #[serde(default = "default_schema_version")]
    pub schema_version: String,
    pub canonical_track_id: String,
    pub kind: WorldEventKind,
    #[serde(with = "time::serde::rfc3339")]
    pub event_timestamp: OffsetDateTime,
    /// Numeric confidence in \([0, 1]\) for automation and analytics.
    #[serde(default = "default_confidence")]
    pub confidence: f32,
    /// Optional coarse band (e.g. 1–5); `None` when not computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence_band: Option<u8>,
    #[serde(default)]
    pub rationale_code: RationaleCode,
    /// Human-readable confidence (logs / UI).
    pub confidence_summary: String,
    /// Human-readable rationale (logs / UI).
    pub rationale_summary: String,
    #[serde(default)]
    pub contributing_local_track_ids: Vec<String>,
    pub policy_mode: ReviewMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform_lineage_ref: Option<String>,
}

fn default_schema_version() -> String {
    "world-event-v1.0".to_string()
}

fn default_confidence() -> f32 {
    0.0
}

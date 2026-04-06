//! Split lineage (child retains parent reference).

use crate::contracts::TrackLineage;

#[must_use]
pub fn split_lineage(parent_track_id: &str) -> TrackLineage {
    TrackLineage {
        parent_track_ids: vec![parent_track_id.to_string()],
        origin_observation_id: None,
    }
}

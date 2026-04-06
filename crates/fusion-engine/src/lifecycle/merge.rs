//! Merge lineage for canonical tracks.

use crate::contracts::TrackLineage;

#[must_use]
pub fn merge_lineage(parent_track_ids: &[String]) -> TrackLineage {
    TrackLineage {
        parent_track_ids: parent_track_ids.to_vec(),
        origin_observation_id: None,
    }
}

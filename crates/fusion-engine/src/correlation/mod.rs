//! Local-track to canonical-track reconciliation.

pub mod async_mode;
pub mod canonical_tracks;
pub mod local_tracks;
pub mod scorer;

pub use async_mode::correlation_due;
pub use canonical_tracks::GreedyCorrelationMode;
pub use local_tracks::{infer_modality, local_track_view};
pub use scorer::{position_distance_m, weighted_correlation_score};

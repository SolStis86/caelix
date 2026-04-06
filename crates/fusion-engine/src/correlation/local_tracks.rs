//! Helpers for building [`LocalTrack`] views (registry by sector is engine-owned).

use crate::config::EngineConfig;
use crate::contracts::{LocalTrack, SensorModality, TrackState};

#[must_use]
pub fn infer_modality(cfg: &EngineConfig, track: &TrackState) -> SensorModality {
    track
        .contributing_sensor_ids
        .first()
        .and_then(|sid| cfg.sensors.iter().find(|s| &s.id == sid).map(|s| s.modality))
        .unwrap_or(SensorModality::Radar)
}

#[must_use]
pub fn local_track_view(cfg: &EngineConfig, track: &TrackState) -> LocalTrack {
    LocalTrack {
        local_track_id: track.track_id.clone(),
        modality: infer_modality(cfg, track),
        sector_id: track.sector_id.clone(),
        state: track.clone(),
    }
}

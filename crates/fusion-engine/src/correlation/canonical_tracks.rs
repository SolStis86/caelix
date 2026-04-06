//! Greedy spatial correlation into merge proposals.

use crate::contracts::{CorrelationContext, CorrelationMerge, CorrelationResult, LocalTrack};
use crate::correlation::scorer::position_distance_m;

/// Merge local tracks in the same sector when ENU distance is within `max_distance_m`.
#[derive(Debug, Clone)]
pub struct GreedyCorrelationMode {
    pub max_distance_m: f64,
}

impl Default for GreedyCorrelationMode {
    fn default() -> Self {
        Self {
            max_distance_m: 75.0,
        }
    }
}

impl crate::CorrelationMode for GreedyCorrelationMode {
    fn correlate(&self, tracks: &[LocalTrack], ctx: &CorrelationContext) -> CorrelationResult {
        let mut merges = Vec::new();
        for i in 0..tracks.len() {
            for j in (i + 1)..tracks.len() {
                if tracks[i].sector_id != tracks[j].sector_id {
                    continue;
                }
                let d = position_distance_m(&tracks[i], &tracks[j]);
                if d > self.max_distance_m {
                    continue;
                }
                let score = 1.0 - d / self.max_distance_m;
                let a = tracks[i].local_track_id.clone();
                let b = tracks[j].local_track_id.clone();
                let (first, second) = if a < b {
                    (a, b)
                } else {
                    (b, a)
                };
                merges.push(CorrelationMerge {
                    canonical_track_id: format!("can-{first}"),
                    local_track_ids: vec![first, second],
                    score,
                });
            }
        }
        CorrelationResult {
            decided_at: ctx.correlation_time,
            merges,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::{
        EntityClass, KinematicEnu, SensorModality, StateVector, TrackLifecycleState, TrackLineage,
        TrackState,
    };
    use crate::CorrelationMode;
    use time::macros::datetime;

    fn local_track(id: &str, pos: [f64; 3]) -> LocalTrack {
        let t = datetime!(2026-04-06 11:00:00 UTC);
        LocalTrack {
            local_track_id: id.to_string(),
            modality: SensorModality::Radar,
            sector_id: "s".to_string(),
            state: TrackState {
                track_id: id.to_string(),
                entity_class: EntityClass::Drone,
                lifecycle_state: TrackLifecycleState::Confirmed,
                last_update_at: t,
                created_at: t,
                sector_id: "s".to_string(),
                state_vector: StateVector::Drone(KinematicEnu {
                    position_m: pos,
                    velocity_mps: [0.0; 3],
                }),
                covariance_6: {
                    let mut c = vec![0.0_f64; 36];
                    for i in 0..6 {
                        c[i * 6 + i] = 25.0;
                    }
                    c
                },
                confidence: 0.9,
                trust_summary: 0.9,
                contributing_sensor_ids: vec![],
                lineage: TrackLineage::default(),
            },
        }
    }

    #[test]
    fn close_tracks_merge() {
        let mode = GreedyCorrelationMode {
            max_distance_m: 50.0,
        };
        let ctx = CorrelationContext {
            site_id: "site".to_string(),
            correlation_time: datetime!(2026-04-06 11:01:00 UTC),
        };
        let a = local_track("lt-1", [0.0, 0.0, 0.0]);
        let b = local_track("lt-2", [10.0, 0.0, 0.0]);
        let r = mode.correlate(&[a, b], &ctx);
        assert_eq!(r.merges.len(), 1);
    }

    #[test]
    fn distant_tracks_no_merge() {
        let mode = GreedyCorrelationMode {
            max_distance_m: 50.0,
        };
        let ctx = CorrelationContext {
            site_id: "site".to_string(),
            correlation_time: datetime!(2026-04-06 11:01:00 UTC),
        };
        let a = local_track("lt-1", [0.0, 0.0, 0.0]);
        let b = local_track("lt-2", [500.0, 0.0, 0.0]);
        let r = mode.correlate(&[a, b], &ctx);
        assert!(r.merges.is_empty());
    }
}

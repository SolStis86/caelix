//! Spatial correlation into merge proposals using **disjoint connected components**
//! (no overlapping pairwise merges sharing a track).

use crate::contracts::{CorrelationContext, CorrelationMerge, CorrelationResult, LocalTrack};
use crate::correlation::scorer::position_distance_m;
use std::collections::HashMap;

/// Union–find for grouping tracks within gate distance.
#[derive(Debug)]
struct Dsu {
    parent: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
        }
    }

    fn find(&mut self, mut i: usize) -> usize {
        while self.parent[i] != i {
            let p = self.parent[i];
            self.parent[i] = self.parent[p];
            i = p;
        }
        i
    }

    fn union(&mut self, i: usize, j: usize) {
        let a = self.find(i);
        let b = self.find(j);
        if a != b {
            self.parent[a] = b;
        }
    }
}

/// Merge local tracks in the same sector when pairwise ENU distance ≤ `max_distance_m`.
/// Emits **one** [`CorrelationMerge`] per connected cluster (≥ 2 tracks), with sorted
/// `local_track_ids` and conservative score = minimum edge score in that cluster.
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
        let n = tracks.len();
        let mut dsu = Dsu::new(n);
        let mut edge_scores: Vec<(usize, usize, f64)> = Vec::new();

        for i in 0..n {
            for j in (i + 1)..n {
                if tracks[i].sector_id != tracks[j].sector_id {
                    continue;
                }
                let d = position_distance_m(&tracks[i], &tracks[j]);
                if d > self.max_distance_m {
                    continue;
                }
                let score = 1.0 - d / self.max_distance_m;
                dsu.union(i, j);
                edge_scores.push((i, j, score));
            }
        }

        let mut members: HashMap<usize, Vec<usize>> = HashMap::new();
        for i in 0..n {
            let r = dsu.find(i);
            members.entry(r).or_default().push(i);
        }

        let mut merges = Vec::new();
        for (_root, idxs) in members {
            if idxs.len() < 2 {
                continue;
            }
            let set: std::collections::HashSet<usize> = idxs.iter().copied().collect();
            let mut min_edge = f64::INFINITY;
            for &(a, b, sc) in &edge_scores {
                if set.contains(&a) && set.contains(&b) {
                    min_edge = min_edge.min(sc);
                }
            }
            let score = if min_edge.is_finite() {
                min_edge
            } else {
                0.0
            };

            let mut ids: Vec<String> = idxs
                .iter()
                .map(|&i| tracks[i].local_track_id.clone())
                .collect();
            ids.sort();
            merges.push(CorrelationMerge {
                canonical_track_id: format!("can-{}", ids[0]),
                local_track_ids: ids,
                score,
            });
        }

        merges.sort_by(|a, b| a.canonical_track_id.cmp(&b.canonical_track_id));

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
        assert_eq!(r.merges[0].local_track_ids.len(), 2);
    }

    #[test]
    fn triangle_is_single_cluster_not_three_pairs() {
        let mode = GreedyCorrelationMode {
            max_distance_m: 50.0,
        };
        let ctx = CorrelationContext {
            site_id: "site".to_string(),
            correlation_time: datetime!(2026-04-06 11:01:00 UTC),
        };
        let a = local_track("lt-1", [0.0, 0.0, 0.0]);
        let b = local_track("lt-2", [10.0, 0.0, 0.0]);
        let c = local_track("lt-3", [5.0, 8.0, 0.0]);
        let r = mode.correlate(&[a, b, c], &ctx);
        assert_eq!(r.merges.len(), 1);
        assert_eq!(r.merges[0].local_track_ids.len(), 3);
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

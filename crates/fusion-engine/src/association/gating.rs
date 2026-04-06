//! χ² gating on 3D position innovations and single-best assignment.
//!
//! ## Batch semantics
//! [`SingleBestChi2Associator`] processes observations in **lexicographic `observation_id` order**
//! and assigns **at most one observation per track** per `solve` call: once a track is claimed,
//! later observations in the batch cannot attach to it (they become new tracks if nothing else
//! gates). [`crate::FusionEngine::ingest`] currently passes a single observation per call, which
//! is the primary supported path until MHT multi-hypothesis batching exists.

use crate::contracts::{
    AssociationAssignment, AssociationContext, AssociationResult, ObservationEnvelope, StateVector,
    TrackState,
};
use crate::frames::position_measurement_enu;
use nalgebra::{SMatrix, SVector, Vector3};
use std::collections::HashSet;

/// Approximate χ²(3) gate threshold for common gate probabilities (no extra stats crate).
#[must_use]
pub fn chi2_gate_threshold_3dof(gate_probability: f64) -> f64 {
    if gate_probability >= 0.9999 {
        18.47
    } else if gate_probability >= 0.999 {
        16.27
    } else if gate_probability >= 0.99 {
        11.34
    } else {
        7.81 // ~0.95
    }
}

fn h_matrix() -> SMatrix<f64, 3, 6> {
    SMatrix::from_row_slice(&[
        1., 0., 0., 0., 0., 0., //
        0., 1., 0., 0., 0., 0., //
        0., 0., 1., 0., 0., 0.,
    ])
}

/// Mahalanobis squared distance for position measurement vs track (3 DOF).
#[must_use]
pub fn position_mahalanobis_squared(track: &TrackState, z: &Vector3<f64>, sigma_meas_m: f64) -> f64 {
    let h = h_matrix();
    let k = match &track.state_vector {
        StateVector::Aircraft(k) | StateVector::Drone(k) | StateVector::AerialMunition(k) => k,
    };
    let x = SVector::<f64, 6>::from_row_slice(&[
        k.position_m[0],
        k.position_m[1],
        k.position_m[2],
        k.velocity_mps[0],
        k.velocity_mps[1],
        k.velocity_mps[2],
    ]);
    let p = SMatrix::<f64, 6, 6>::from_row_slice(&track.covariance_6);
    let r = SMatrix::<f64, 3, 3>::identity() * sigma_meas_m.powi(2);
    let hx = h * x;
    let nu = z - hx;
    let s = h * p * h.transpose() + r;
    let s_inv = s.try_inverse().unwrap_or_else(SMatrix::identity);
    (s_inv * nu).dot(&nu)
}

/// Single-best χ² gate with **unique track usage** within one batch (deterministic).
#[derive(Debug, Clone)]
pub struct SingleBestChi2Associator {
    pub sigma_meas_m: f64,
    pub chi2_threshold: f64,
}

impl Default for SingleBestChi2Associator {
    fn default() -> Self {
        Self {
            sigma_meas_m: 25.0,
            chi2_threshold: chi2_gate_threshold_3dof(0.9999),
        }
    }
}

impl crate::AssociationSolver for SingleBestChi2Associator {
    fn solve(
        &self,
        tracks: &[TrackState],
        observations: &[ObservationEnvelope],
        ctx: &AssociationContext,
    ) -> AssociationResult {
        let decided_at = observations
            .last()
            .map(|o| o.observed_at)
            .unwrap_or(ctx.scan_time);

        let mut order: Vec<usize> = (0..observations.len()).collect();
        order.sort_by_key(|&i| observations[i].observation_id.as_str());

        let mut claimed_tracks: HashSet<String> = HashSet::new();
        let mut slot: Vec<Option<AssociationAssignment>> = vec![None; observations.len()];

        for &i in &order {
            let obs = &observations[i];
            let Some(z) = position_measurement_enu(obs) else {
                slot[i] = Some(AssociationAssignment {
                    observation_id: obs.observation_id.clone(),
                    track_id: None,
                    is_new_track: true,
                });
                continue;
            };

            let mut best: Option<(f64, &TrackState)> = None;
            for t in tracks {
                if claimed_tracks.contains(&t.track_id) {
                    continue;
                }
                let m2 = position_mahalanobis_squared(t, &z, self.sigma_meas_m);
                if m2 <= self.chi2_threshold {
                    let replace = match best {
                        None => true,
                        Some((bm, bt)) => {
                            m2 < bm - 1e-12
                                || (m2 - bm).abs() <= 1e-12 && t.track_id < bt.track_id
                        }
                    };
                    if replace {
                        best = Some((m2, t));
                    }
                }
            }

            slot[i] = Some(match best {
                Some((_, t)) => {
                    claimed_tracks.insert(t.track_id.clone());
                    AssociationAssignment {
                        observation_id: obs.observation_id.clone(),
                        track_id: Some(t.track_id.clone()),
                        is_new_track: false,
                    }
                }
                None => AssociationAssignment {
                    observation_id: obs.observation_id.clone(),
                    track_id: None,
                    is_new_track: true,
                },
            });
        }

        let assignments = slot
            .into_iter()
            .enumerate()
            .map(|(i, a)| a.unwrap_or_else(|| AssociationAssignment {
                observation_id: observations[i].observation_id.clone(),
                track_id: None,
                is_new_track: true,
            }))
            .collect();

        AssociationResult {
            decided_at,
            assignments,
            hypothesis_id: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AssociationSolver;
    use crate::contracts::{
        EntityClass, FrameRef, KinematicEnu, Measurement, Quality, RadarMeasurement, SensorModality,
        StateVector, TrackLifecycleState, TrackLineage,
    };
    use time::macros::datetime;

    fn track_at(pos: [f64; 3], id: &str) -> TrackState {
        TrackState {
            track_id: id.to_string(),
            entity_class: EntityClass::Drone,
            lifecycle_state: TrackLifecycleState::Tentative,
            last_update_at: datetime!(2026-04-05 21:00:00 UTC),
            created_at: datetime!(2026-04-05 21:00:00 UTC),
            sector_id: "s".to_string(),
            state_vector: StateVector::Drone(KinematicEnu {
                position_m: pos,
                velocity_mps: [0.0; 3],
            }),
            covariance_6: {
                let mut c = vec![0.0_f64; 36];
                for i in 0..6 {
                    c[i * 6 + i] = if i < 3 { 100.0_f64 } else { 400.0 };
                }
                c
            },
            confidence: 0.8,
            trust_summary: 0.9,
            contributing_sensor_ids: vec![],
            lineage: TrackLineage::default(),
        }
    }

    fn obs_at(obs_id: &str, pos: [f64; 3]) -> ObservationEnvelope {
        ObservationEnvelope {
            schema_version: "observation-envelope-v1.0".to_string(),
            observation_id: obs_id.to_string(),
            sensor_id: "r".to_string(),
            sensor_modality: SensorModality::Radar,
            observed_at: datetime!(2026-04-05 21:00:01 UTC),
            ingested_at: datetime!(2026-04-05 21:00:02 UTC),
            frame_ref: FrameRef::SensorLocal {
                sensor_mount_id: "m".to_string(),
            },
            measurement: Measurement::Radar(RadarMeasurement {
                range_m: Some(1.0),
                azimuth_rad: Some(0.0),
                elevation_rad: Some(0.0),
                ..Default::default()
            }),
            quality: Quality {
                score: 0.9,
                degraded: false,
            },
            entity_hint: None,
            trust_score: None,
            transform_chain_version: None,
            metadata: None,
            extensions: vec![],
            classification_hypotheses: None,
            source_latency_ms: None,
            calibration_bundle_version: None,
            position_hint_enu_m: Some(pos),
        }
    }

    #[test]
    fn gates_nearest_track() {
        let t1 = track_at([0.0, 0.0, 0.0], "b");
        let t2 = track_at([5000.0, 0.0, 0.0], "a");
        let obs = obs_at("o1", [10.0, 0.0, 0.0]);
        let solver = SingleBestChi2Associator::default();
        let ctx = AssociationContext {
            sector_id: "s".to_string(),
            site_id: "site".to_string(),
            scan_time: obs.observed_at,
            config_snapshot_id: String::new(),
        };
        let res = solver.solve(&[t1, t2], std::slice::from_ref(&obs), &ctx);
        assert_eq!(res.assignments.len(), 1);
        assert_eq!(res.assignments[0].track_id.as_deref(), Some("b"));
    }

    #[test]
    fn batch_second_obs_does_not_steal_same_track() {
        let t1 = track_at([0.0, 0.0, 0.0], "only");
        let o1 = obs_at("a", [1.0, 0.0, 0.0]);
        let o2 = obs_at("b", [1.0, 0.0, 0.0]);
        let solver = SingleBestChi2Associator::default();
        let ctx = AssociationContext {
            sector_id: "s".to_string(),
            site_id: "site".to_string(),
            scan_time: o1.observed_at,
            config_snapshot_id: String::new(),
        };
        let res = solver.solve(&[t1], &[o1, o2], &ctx);
        assert_eq!(res.assignments.len(), 2);
        assert_eq!(res.assignments[0].track_id.as_deref(), Some("only"));
        assert!(res.assignments[1].is_new_track);
    }
}

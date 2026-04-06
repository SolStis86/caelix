//! Constant-velocity Gaussian predict / update on 6-state ENU (pos+vel).

use crate::contracts::{
    KinematicEnu, ObservationEnvelope, StateVector, TrackLifecycleState, TrackLineage, TrackState,
};
use crate::frames::position_measurement_enu;
use nalgebra::{SMatrix, SVector, Vector3};

const DIM: usize = 6;

fn h_matrix() -> SMatrix<f64, 3, DIM> {
    SMatrix::from_row_slice(&[
        1., 0., 0., 0., 0., 0., //
        0., 1., 0., 0., 0., 0., //
        0., 0., 1., 0., 0., 0.,
    ])
}

fn state_to_vec(sv: &StateVector) -> SVector<f64, DIM> {
    let k = match sv {
        StateVector::Aircraft(k) | StateVector::Drone(k) | StateVector::AerialMunition(k) => k,
    };
    SVector::from_row_slice(&[
        k.position_m[0],
        k.position_m[1],
        k.position_m[2],
        k.velocity_mps[0],
        k.velocity_mps[1],
        k.velocity_mps[2],
    ])
}

fn vec_to_state(vec: &SVector<f64, DIM>, class: &StateVector) -> StateVector {
    let k = KinematicEnu {
        position_m: [vec[0], vec[1], vec[2]],
        velocity_mps: [vec[3], vec[4], vec[5]],
    };
    match class {
        StateVector::Aircraft(_) => StateVector::Aircraft(k),
        StateVector::Drone(_) => StateVector::Drone(k),
        StateVector::AerialMunition(_) => StateVector::AerialMunition(k),
    }
}

fn cov_from_rowmajor(v: &[f64]) -> SMatrix<f64, DIM, DIM> {
    SMatrix::from_row_slice(v)
}

fn cov_to_rowmajor(m: &SMatrix<f64, DIM, DIM>) -> Vec<f64> {
    m.iter().copied().collect()
}

/// Diagonal measurement noise σ (metres) on each ENU axis for Cartesian radar / hint updates.
#[derive(Debug, Clone)]
pub struct GaussianCvEstimator {
    pub sigma_pos_meas_m: f64,
    pub q_pos: f64,
    pub q_vel: f64,
}

impl Default for GaussianCvEstimator {
    fn default() -> Self {
        Self {
            sigma_pos_meas_m: 25.0,
            q_pos: 0.05,
            q_vel: 2.0,
        }
    }
}

impl GaussianCvEstimator {
    /// `F` for constant velocity over `dt_s` seconds.
    fn f_matrix(dt_s: f64) -> SMatrix<f64, DIM, DIM> {
        let mut f = SMatrix::identity();
        for i in 0..3 {
            f[(i, i + 3)] = dt_s;
        }
        f
    }

    fn q_matrix(&self, dt_s: f64) -> SMatrix<f64, DIM, DIM> {
        let mut q = SMatrix::<f64, DIM, DIM>::zeros();
        for i in 0..3 {
            q[(i, i)] = self.q_pos * dt_s.max(1e-6);
            q[(i + 3, i + 3)] = self.q_vel * dt_s.max(1e-6);
        }
        q
    }

    /// Predict state and covariance forward by `dt_s`.
    #[must_use]
    pub fn predict_state(&self, state: &TrackState, dt_s: f64) -> TrackState {
        let dt_s = dt_s.max(1e-6);
        let f = Self::f_matrix(dt_s);
        let x = state_to_vec(&state.state_vector);
        let p = cov_from_rowmajor(&state.covariance_6);
        let q = self.q_matrix(dt_s);
        let x_new = f * x;
        let p_new = f * p * f.transpose() + q;
        let mut out = state.clone();
        out.state_vector = vec_to_state(&x_new, &state.state_vector);
        out.covariance_6 = cov_to_rowmajor(&p_new);
        out
    }

    /// Kalman update with position measurement `z` (ENU metres).
    #[must_use]
    pub fn update_with_position(&self, state: &TrackState, z: &Vector3<f64>) -> TrackState {
        let h = h_matrix();
        let x = state_to_vec(&state.state_vector);
        let p = cov_from_rowmajor(&state.covariance_6);
        let r = SMatrix::<f64, 3, 3>::identity() * self.sigma_pos_meas_m.powi(2);
        let hx = h * x;
        let nu = z - hx;
        let s = h * p * h.transpose() + r;
        let s_inv = s.try_inverse().unwrap_or_else(SMatrix::identity);
        let k_gain = p * h.transpose() * s_inv;
        let x_new = x + k_gain * nu;
        let i = SMatrix::<f64, DIM, DIM>::identity();
        let kh = k_gain * h;
        let p_new = (i - kh) * p * (i - kh).transpose() + k_gain * r * k_gain.transpose();
        let mut out = state.clone();
        out.state_vector = vec_to_state(&x_new, &state.state_vector);
        out.covariance_6 = cov_to_rowmajor(&p_new);
        out
    }
}

impl crate::StateEstimator for GaussianCvEstimator {
    fn predict(&self, state: &TrackState, dt_s: f64) -> TrackState {
        self.predict_state(state, dt_s)
    }

    fn update(&self, state: &TrackState, obs: &ObservationEnvelope) -> TrackState {
        let Some(z) = position_measurement_enu(obs) else {
            return state.clone();
        };
        self.update_with_position(state, &z)
    }
}

/// Build an initial track from the first hit (zero initial velocity, loose covariance).
#[must_use]
pub fn initial_track_from_obs(
    track_id: impl Into<String>,
    sector_id: impl Into<String>,
    obs: &ObservationEnvelope,
    entity_class: crate::contracts::EntityClass,
) -> Option<TrackState> {
    let z = position_measurement_enu(obs)?;
    let k = KinematicEnu {
        position_m: [z.x, z.y, z.z],
        velocity_mps: [0.0, 0.0, 0.0],
    };
    let state_vector = match entity_class {
        crate::contracts::EntityClass::Aircraft => StateVector::Aircraft(k),
        crate::contracts::EntityClass::Drone => StateVector::Drone(k),
        crate::contracts::EntityClass::AerialMunition => StateVector::AerialMunition(k),
    };
    let mut p = SMatrix::<f64, DIM, DIM>::zeros();
    for i in 0..3 {
        p[(i, i)] = 50.0_f64.powi(2);
        p[(i + 3, i + 3)] = 100.0_f64.powi(2);
    }
    Some(TrackState {
        track_id: track_id.into(),
        entity_class,
        lifecycle_state: TrackLifecycleState::Tentative,
        last_update_at: obs.observed_at,
        created_at: obs.observed_at,
        sector_id: sector_id.into(),
        state_vector,
        covariance_6: cov_to_rowmajor(&p),
        confidence: obs.quality.score,
        trust_summary: obs.trust_score.unwrap_or(0.0),
        contributing_sensor_ids: vec![obs.sensor_id.clone()],
        lineage: TrackLineage {
            origin_observation_id: Some(obs.observation_id.clone()),
            ..Default::default()
        },
    })
}

/// Entity class hint from optional `entity_hint` string (defaults to drone).
#[must_use]
pub fn entity_class_from_obs(obs: &ObservationEnvelope) -> crate::contracts::EntityClass {
    match obs.entity_hint.as_deref() {
        Some("aircraft") | Some("manned") => crate::contracts::EntityClass::Aircraft,
        Some("munition") | Some("missile") => crate::contracts::EntityClass::AerialMunition,
        _ => crate::contracts::EntityClass::Drone,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::{
        FrameRef, Measurement, Quality, RadarMeasurement, SensorModality,
    };
    use time::macros::datetime;

    fn radar_obs(range: f64, az: f64) -> ObservationEnvelope {
        ObservationEnvelope {
            schema_version: "observation-envelope-v1.0".to_string(),
            observation_id: "o1".to_string(),
            sensor_id: "r1".to_string(),
            sensor_modality: SensorModality::Radar,
            observed_at: datetime!(2026-04-05 21:00:00 UTC),
            ingested_at: datetime!(2026-04-05 21:00:01 UTC),
            frame_ref: FrameRef::SensorLocal {
                sensor_mount_id: "m".to_string(),
            },
            measurement: Measurement::Radar(RadarMeasurement {
                range_m: Some(range),
                azimuth_rad: Some(az),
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
            position_hint_enu_m: None,
        }
    }

    #[test]
    fn predict_moves_constant_velocity() {
        let obs = radar_obs(1000.0, 0.0);
        let t0 = initial_track_from_obs("t1", "default", &obs, crate::contracts::EntityClass::Drone)
            .unwrap();
        let est = GaussianCvEstimator::default();
        let mut moving = t0.clone();
        if let crate::contracts::StateVector::Drone(ref mut k) = moving.state_vector {
            k.velocity_mps = [10.0, 0.0, 0.0];
        }
        let p = est.predict_state(&moving, 1.0);
        if let crate::contracts::StateVector::Drone(k) = p.state_vector {
            assert!((k.position_m[0] - 10.0).abs() < 1.0, "east");
            assert!((k.position_m[1] - 1000.0).abs() < 1.0, "north");
        } else {
            panic!("expected drone");
        }
    }
}

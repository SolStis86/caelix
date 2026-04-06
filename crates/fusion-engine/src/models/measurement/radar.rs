//! Cartesian ENU radar / position-hint measurement model.

use crate::contracts::{
    Innovation, MeasurementVector, ObservationEnvelope, SensorModality, StateVector, TrackState,
};
use crate::frames::position_measurement_enu;
use nalgebra::{SMatrix, Vector3};

/// Uses [`position_measurement_enu`](crate::frames::position_measurement_enu) vs predicted ENU position.
#[derive(Debug, Clone)]
pub struct RadarCartesianEnuModel {
    pub sigma_pos_m: f64,
}

impl Default for RadarCartesianEnuModel {
    fn default() -> Self {
        Self { sigma_pos_m: 25.0 }
    }
}

impl crate::MeasurementModel for RadarCartesianEnuModel {
    fn supports(&self, obs: &ObservationEnvelope) -> bool {
        obs.sensor_modality == SensorModality::Radar && position_measurement_enu(obs).is_some()
    }

    fn predict_measurement(&self, state: &StateVector) -> MeasurementVector {
        let k = match state {
            StateVector::Aircraft(k) | StateVector::Drone(k) | StateVector::AerialMunition(k) => k,
        };
        MeasurementVector {
            elements: k.position_m.to_vec(),
        }
    }

    fn innovation(&self, state: &TrackState, obs: &ObservationEnvelope) -> Innovation {
        let z = position_measurement_enu(obs).unwrap_or_else(Vector3::zeros);
        let pred = self.predict_measurement(&state.state_vector);
        let hx = Vector3::new(pred.elements[0], pred.elements[1], pred.elements[2]);
        let nu = z - hx;
        let h = SMatrix::<f64, 3, 6>::from_row_slice(&[
            1., 0., 0., 0., 0., 0., //
            0., 1., 0., 0., 0., 0., //
            0., 0., 1., 0., 0., 0.,
        ]);
        let p = SMatrix::<f64, 6, 6>::from_row_slice(&state.covariance_6);
        let r = SMatrix::<f64, 3, 3>::identity() * self.sigma_pos_m.powi(2);
        let s = h * p * h.transpose() + r;
        let tr_s: f64 = s.diagonal().sum();
        Innovation {
            residual: vec![nu.x, nu.y, nu.z],
            innovation_covariance_trace: tr_s,
            computed_at: obs.observed_at,
        }
    }
}

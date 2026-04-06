//! Weighted kinematic correlation score (signature slot reserved).

use crate::contracts::{LocalTrack, StateVector};
use nalgebra::Vector3;

fn position_vec(sv: &StateVector) -> Vector3<f64> {
    match sv {
        StateVector::Aircraft(k) | StateVector::Drone(k) | StateVector::AerialMunition(k) => {
            Vector3::new(k.position_m[0], k.position_m[1], k.position_m[2])
        }
    }
}

#[must_use]
pub fn position_distance_m(a: &LocalTrack, b: &LocalTrack) -> f64 {
    let pa = position_vec(&a.state.state_vector);
    let pb = position_vec(&b.state.state_vector);
    (pa - pb).norm()
}

/// Kinematic term only; `signature_weight` reserved (MVP passes 0).
#[must_use]
pub fn weighted_correlation_score(
    a: &LocalTrack,
    b: &LocalTrack,
    w_kinematic: f64,
    _signature_weight: f64,
) -> f64 {
    let d = position_distance_m(a, b);
    w_kinematic / d.max(1.0)
}

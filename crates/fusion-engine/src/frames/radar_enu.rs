//! Radar spherical → site ENU position (Wave-1, sensor at site origin).

use crate::contracts::{EoirMeasurement, Measurement, ObservationEnvelope, RadarMeasurement};
use nalgebra::Vector3;

/// Azimuth convention: **clockwise from North** toward East (navigation bearing in radians).
/// Elevation: radians **above** the local horizontal plane. Missing elevation defaults to `0`.
///
/// The sensor is assumed coincident with the site ENU origin (no lever arm). Use
/// [`ObservationEnvelope::position_hint_enu_m`](crate::contracts::ObservationEnvelope::position_hint_enu_m)
/// when the adapter already has a Cartesian fix.
#[must_use]
pub fn radar_spherical_to_enu(r: &RadarMeasurement) -> Option<Vector3<f64>> {
    let range_m = r.range_m?;
    let azimuth_from_north_rad = r.azimuth_rad?;
    let el = r.elevation_rad.unwrap_or(0.0);
    let horiz = range_m * el.cos();
    let north_m = horiz * azimuth_from_north_rad.cos();
    let east_m = horiz * azimuth_from_north_rad.sin();
    let up_m = range_m * el.sin();
    Some(Vector3::new(east_m, north_m, up_m))
}

/// EO/IR bearing + depth as a local spherical fix (same azimuth convention as radar).
#[must_use]
pub fn eoir_spherical_to_enu(e: &EoirMeasurement) -> Option<Vector3<f64>> {
    let r = e.depth_estimate_m?;
    let azimuth_from_north_rad = e.azimuth_rad?;
    let el = e.elevation_rad.unwrap_or(0.0);
    let horiz = r * el.cos();
    let north_m = horiz * azimuth_from_north_rad.cos();
    let east_m = horiz * azimuth_from_north_rad.sin();
    let up_m = r * el.sin();
    Some(Vector3::new(east_m, north_m, up_m))
}

/// ENU position from the measurement body only (no `position_hint_enu_m`).
#[must_use]
pub fn position_from_measurement_body_enu(obs: &ObservationEnvelope) -> Option<Vector3<f64>> {
    match &obs.measurement {
        Measurement::Radar(r) => radar_spherical_to_enu(r),
        Measurement::Telemetry(t) => t
            .position_enu_m
            .map(|p| Vector3::new(p[0], p[1], p[2])),
        Measurement::Eoir(e) => eoir_spherical_to_enu(e),
    }
}

/// Resolve a Cartesian ENU position (metres) for association / filtering.
/// Adapter [`ObservationEnvelope::position_hint_enu_m`](crate::contracts::ObservationEnvelope::position_hint_enu_m) is preferred when present.
#[must_use]
pub fn position_measurement_enu(obs: &ObservationEnvelope) -> Option<Vector3<f64>> {
    if let Some(h) = obs.position_hint_enu_m {
        return Some(Vector3::new(h[0], h[1], h[2]));
    }
    position_from_measurement_body_enu(obs)
}

/// ENU fix for **sector routing**: measurement-derived position first, then adapter hint as fallback.
#[must_use]
pub fn routing_position_enu_m(obs: &ObservationEnvelope) -> Option<Vector3<f64>> {
    position_from_measurement_body_enu(obs).or_else(|| {
        obs.position_hint_enu_m
            .map(|h| Vector3::new(h[0], h[1], h[2]))
    })
}

#[must_use]
pub fn observation_has_position_meas(obs: &ObservationEnvelope) -> bool {
    position_measurement_enu(obs).is_some()
}

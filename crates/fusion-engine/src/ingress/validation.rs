//! Ingress validation: required fields, coherence, sparse-but-valid measurements.

use crate::contracts::{
    EoirMeasurement, Measurement, ObservationEnvelope, Quality, RadarMeasurement, SensorModality,
    TelemetryMeasurement,
};
use std::f64::consts::PI;
use thiserror::Error;

/// Validation failure at the ingress boundary.
#[derive(Debug, Error, PartialEq)]
pub enum ValidationError {
    #[error("observation_id must be non-empty")]
    EmptyObservationId,
    #[error("sensor_id must be non-empty")]
    EmptySensorId,
    #[error("unknown sensor_modality is not accepted at ingress")]
    UnknownModality,
    #[error("ingested_at must not be before observed_at")]
    IngestedBeforeObserved,
    #[error("quality.score must be in [0, 1]")]
    QualityScoreOutOfRange,
    #[error("trust_score must be in [0.0, 1.0] when present")]
    TrustScoreOutOfRange,
    #[error("measurement kind does not match sensor_modality")]
    ModalityMeasurementMismatch,
    #[error("radar measurement has no range, angle, or range-rate fields")]
    RadarMeasurementTooSparse,
    #[error("eoir measurement has no bearing, bbox, or depth fields")]
    EoirMeasurementTooSparse,
    #[error("telemetry measurement has no position or lat/lon fields")]
    TelemetryMeasurementTooSparse,
    #[error("unsupported observation schema_version: {0}")]
    SchemaVersionUnsupported(String),
    #[error("radar range_m must be non-negative when present")]
    RadarRangeNegative,
    #[error("radar azimuth_rad out of expected bounds [-π, π]")]
    RadarAzimuthOutOfRange,
    #[error("radar elevation_rad out of expected bounds [-π/2, π/2]")]
    RadarElevationOutOfRange,
    #[error("telemetry latitude_deg out of [-90, 90]")]
    TelemetryLatitudeOutOfRange,
    #[error("telemetry longitude_deg out of [-180, 180]")]
    TelemetryLongitudeOutOfRange,
    #[error("telemetry heading_deg out of [0, 360)")]
    TelemetryHeadingOutOfRange,
    #[error("eoir depth_estimate_m must be non-negative when present")]
    EoirDepthNegative,
    #[error("eoir bbox must satisfy x1<=x2 and y1<=y2 when present")]
    EoirBboxInvalid,
}

/// Validate structural and sparse-payload rules for an [`ObservationEnvelope`].
pub fn validate_envelope(obs: &ObservationEnvelope) -> Result<(), ValidationError> {
    if obs.observation_id.is_empty() {
        return Err(ValidationError::EmptyObservationId);
    }
    if obs.sensor_id.is_empty() {
        return Err(ValidationError::EmptySensorId);
    }
    if obs.sensor_modality == SensorModality::Unknown {
        return Err(ValidationError::UnknownModality);
    }
    if obs.ingested_at < obs.observed_at {
        return Err(ValidationError::IngestedBeforeObserved);
    }
    validate_schema_version(&obs.schema_version)?;
    validate_quality(&obs.quality)?;
    if let Some(t) = obs.trust_score {
        if !(0.0..=1.0).contains(&t) {
            return Err(ValidationError::TrustScoreOutOfRange);
        }
    }
    modality_matches_measurement(obs.sensor_modality, &obs.measurement)?;
    validate_measurement_sparse(&obs.measurement)?;
    validate_measurement_physics(&obs.measurement)?;
    Ok(())
}

fn validate_schema_version(s: &str) -> Result<(), ValidationError> {
    let t = s.trim();
    if t.starts_with("observation-envelope-v1.") {
        return Ok(());
    }
    if t == "observation-envelope-v1.0" {
        return Ok(());
    }
    Err(ValidationError::SchemaVersionUnsupported(s.to_string()))
}

fn validate_quality(q: &Quality) -> Result<(), ValidationError> {
    if !(0.0..=1.0).contains(&q.score) {
        return Err(ValidationError::QualityScoreOutOfRange);
    }
    Ok(())
}

fn modality_matches_measurement(
    modality: SensorModality,
    measurement: &Measurement,
) -> Result<(), ValidationError> {
    let ok = matches!(
        (modality, measurement),
        (SensorModality::Radar, Measurement::Radar(_))
            | (SensorModality::Eoir, Measurement::Eoir(_))
            | (SensorModality::Telemetry, Measurement::Telemetry(_))
    );
    if ok {
        Ok(())
    } else {
        Err(ValidationError::ModalityMeasurementMismatch)
    }
}

fn validate_measurement_sparse(m: &Measurement) -> Result<(), ValidationError> {
    match m {
        Measurement::Radar(r) => validate_radar_sparse(r),
        Measurement::Eoir(e) => validate_eoir_sparse(e),
        Measurement::Telemetry(t) => validate_telemetry_sparse(t),
    }
}

fn validate_measurement_physics(m: &Measurement) -> Result<(), ValidationError> {
    match m {
        Measurement::Radar(r) => validate_radar_physics(r),
        Measurement::Eoir(e) => validate_eoir_physics(e),
        Measurement::Telemetry(t) => validate_telemetry_physics(t),
    }
}

fn validate_radar_sparse(r: &RadarMeasurement) -> Result<(), ValidationError> {
    let has = r.range_m.is_some()
        || r.azimuth_rad.is_some()
        || r.elevation_rad.is_some()
        || r.range_rate_mps.is_some();
    if has {
        Ok(())
    } else {
        Err(ValidationError::RadarMeasurementTooSparse)
    }
}

fn validate_radar_physics(r: &RadarMeasurement) -> Result<(), ValidationError> {
    if let Some(d) = r.range_m {
        if d < 0.0 {
            return Err(ValidationError::RadarRangeNegative);
        }
    }
    if let Some(a) = r.azimuth_rad {
        if !(-PI..=PI).contains(&a) {
            return Err(ValidationError::RadarAzimuthOutOfRange);
        }
    }
    if let Some(e) = r.elevation_rad {
        if !(-PI / 2.0..=PI / 2.0).contains(&e) {
            return Err(ValidationError::RadarElevationOutOfRange);
        }
    }
    Ok(())
}

fn validate_eoir_sparse(e: &EoirMeasurement) -> Result<(), ValidationError> {
    let has = e.azimuth_rad.is_some()
        || e.elevation_rad.is_some()
        || e.bbox.is_some()
        || e.depth_estimate_m.is_some();
    if has {
        Ok(())
    } else {
        Err(ValidationError::EoirMeasurementTooSparse)
    }
}

fn validate_eoir_physics(e: &EoirMeasurement) -> Result<(), ValidationError> {
    if let Some(d) = e.depth_estimate_m {
        if d < 0.0 {
            return Err(ValidationError::EoirDepthNegative);
        }
    }
    if let Some(b) = e.bbox {
        let x1 = b[0];
        let y1 = b[1];
        let x2 = b[2];
        let y2 = b[3];
        if x1 > x2 || y1 > y2 {
            return Err(ValidationError::EoirBboxInvalid);
        }
    }
    Ok(())
}

fn validate_telemetry_sparse(t: &TelemetryMeasurement) -> Result<(), ValidationError> {
    let has = t.latitude_deg.is_some() && t.longitude_deg.is_some() || t.position_enu_m.is_some();
    if has {
        Ok(())
    } else {
        Err(ValidationError::TelemetryMeasurementTooSparse)
    }
}

fn validate_telemetry_physics(t: &TelemetryMeasurement) -> Result<(), ValidationError> {
    if let Some(lat) = t.latitude_deg {
        if !(-90.0..=90.0).contains(&lat) {
            return Err(ValidationError::TelemetryLatitudeOutOfRange);
        }
    }
    if let Some(lon) = t.longitude_deg {
        if !(-180.0..=180.0).contains(&lon) {
            return Err(ValidationError::TelemetryLongitudeOutOfRange);
        }
    }
    if let Some(h) = t.heading_deg {
        if !(0.0..360.0).contains(&h) {
            return Err(ValidationError::TelemetryHeadingOutOfRange);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::{FrameRef, Quality};
    use time::macros::datetime;

    fn minimal_radar_envelope(obs_id: &str) -> ObservationEnvelope {
        ObservationEnvelope {
            schema_version: "observation-envelope-v1.0".to_string(),
            observation_id: obs_id.to_string(),
            sensor_id: "radar-1".to_string(),
            sensor_modality: SensorModality::Radar,
            observed_at: datetime!(2026-04-05 21:00:00 UTC),
            ingested_at: datetime!(2026-04-05 21:00:01 UTC),
            frame_ref: FrameRef::SensorLocal {
                sensor_mount_id: "m1".to_string(),
            },
            measurement: Measurement::Radar(RadarMeasurement {
                azimuth_rad: Some(0.1),
                ..Default::default()
            }),
            quality: Quality {
                score: 0.5,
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
    fn sparse_radar_passes() {
        assert!(validate_envelope(&minimal_radar_envelope("a")).is_ok());
    }

    #[test]
    fn empty_id_fails() {
        let mut o = minimal_radar_envelope("x");
        o.observation_id = String::new();
        assert_eq!(
            validate_envelope(&o),
            Err(ValidationError::EmptyObservationId)
        );
    }

    #[test]
    fn bad_schema_version() {
        let mut o = minimal_radar_envelope("z");
        o.schema_version = "observation-envelope-v99.0".to_string();
        assert!(matches!(
            validate_envelope(&o),
            Err(ValidationError::SchemaVersionUnsupported(_))
        ));
    }

    #[test]
    fn negative_radar_range() {
        let mut o = minimal_radar_envelope("r");
        o.measurement = Measurement::Radar(RadarMeasurement {
            range_m: Some(-1.0),
            azimuth_rad: Some(0.0),
            ..Default::default()
        });
        assert_eq!(
            validate_envelope(&o),
            Err(ValidationError::RadarRangeNegative)
        );
    }
}

//! Ingress validation: required fields, coherence, sparse-but-valid measurements.

use crate::contracts::{
    EoirMeasurement, Measurement, ObservationEnvelope, Quality, RadarMeasurement, SensorModality,
    TelemetryMeasurement,
};
use thiserror::Error;

/// Validation failure at the ingress boundary.
#[derive(Debug, Error, PartialEq, Eq)]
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
    #[error("measurement kind does not match sensor_modality")]
    ModalityMeasurementMismatch,
    #[error("radar measurement has no range, angle, or range-rate fields")]
    RadarMeasurementTooSparse,
    #[error("eoir measurement has no bearing, bbox, or depth fields")]
    EoirMeasurementTooSparse,
    #[error("telemetry measurement has no position or lat/lon fields")]
    TelemetryMeasurementTooSparse,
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
    validate_quality(&obs.quality)?;
    modality_matches_measurement(obs.sensor_modality, &obs.measurement)?;
    validate_measurement_sparse(&obs.measurement)?;
    Ok(())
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

fn validate_telemetry_sparse(t: &TelemetryMeasurement) -> Result<(), ValidationError> {
    let has = t.latitude_deg.is_some() && t.longitude_deg.is_some() || t.position_enu_m.is_some();
    if has {
        Ok(())
    } else {
        Err(ValidationError::TelemetryMeasurementTooSparse)
    }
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
}

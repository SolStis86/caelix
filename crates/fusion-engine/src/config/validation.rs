//! Semantic validation for [`EngineConfig`](super::schema::EngineConfig) after deserialization.

use crate::config::schema::{EngineConfig, FusionFrameKind, SectorGeometry};
use std::collections::HashSet;
use thiserror::Error;

/// Configuration failed semantic validation (precise reasons).
#[derive(Debug, Error, PartialEq, Clone)]
pub enum ConfigValidationError {
    #[error("site.id must be non-empty")]
    EmptySiteId,
    #[error("fusion_frame.kind ENU requires fusion_frame.origin")]
    EnuOriginRequired,
    #[error("sector id must be non-empty")]
    EmptySectorId,
    #[error("duplicate sector id: {0}")]
    DuplicateSectorId(String),
    #[error("sensor id must be non-empty")]
    EmptySensorId,
    #[error("duplicate sensor id: {0}")]
    DuplicateSensorId(String),
    #[error("sensor baseline_trust_score must be in [0.0, 1.0], got {0}")]
    TrustScoreOutOfRange(f32),
    #[error("association.gate_probability must be in (0.0, 1.0), got {0}")]
    GateProbabilityOutOfRange(f64),
    #[error("association.hypothesis_depth must be > 0")]
    HypothesisDepthZero,
    #[error("association.hypothesis_cap must be > 0")]
    HypothesisCapZero,
    #[error("lifecycle.confirm_obs_count must be > 0")]
    ConfirmObsCountZero,
    #[error("lifecycle.coasting_timeout_s must be > 0")]
    CoastingTimeoutNonPositive,
    #[error("lifecycle.fast_confirm_obs_count must be > 0")]
    FastConfirmObsCountZero,
    #[error("lifecycle.fast_confirm_trust_threshold must be in (0, 1] when ≤ 1, or > 1 to disable; got {0}")]
    FastConfirmTrustOutOfRange(f32),
    #[error("correlation.async_cadence_ms must be > 0")]
    CorrelationCadenceZero,
    #[error("oosm.replay_window_s must be > 0")]
    OosmReplayWindowNonPositive,
    #[error("sensor modality must not be Unknown for configured sensors")]
    SensorModalityUnknown,
    #[error("sector geometry has invalid bounds for sector {0}")]
    InvalidSectorGeometry(String),
}

/// Validate an [`EngineConfig`] invariants. Call after JSON deserialization.
pub fn validate_engine_config(cfg: &EngineConfig) -> Result<(), ConfigValidationError> {
    if cfg.site.id.trim().is_empty() {
        return Err(ConfigValidationError::EmptySiteId);
    }

    match cfg.site.fusion_frame.kind {
        FusionFrameKind::Enu => {
            if cfg.site.fusion_frame.origin.is_none() {
                return Err(ConfigValidationError::EnuOriginRequired);
            }
        }
    }

    let mut seen_sectors = HashSet::new();
    for s in &cfg.sectors {
        if s.id.trim().is_empty() {
            return Err(ConfigValidationError::EmptySectorId);
        }
        if !seen_sectors.insert(s.id.clone()) {
            return Err(ConfigValidationError::DuplicateSectorId(s.id.clone()));
        }
        validate_sector_geometry(&s.id, &s.geometry)?;
    }

    let mut seen_sensors = HashSet::new();
    for s in &cfg.sensors {
        if s.id.trim().is_empty() {
            return Err(ConfigValidationError::EmptySensorId);
        }
        if !seen_sensors.insert(s.id.clone()) {
            return Err(ConfigValidationError::DuplicateSensorId(s.id.clone()));
        }
        if !(0.0..=1.0).contains(&s.baseline_trust_score) {
            return Err(ConfigValidationError::TrustScoreOutOfRange(
                s.baseline_trust_score,
            ));
        }
        if s.modality == crate::contracts::SensorModality::Unknown {
            return Err(ConfigValidationError::SensorModalityUnknown);
        }
    }

    let gp = cfg.association.gate_probability;
    if !(gp > 0.0 && gp < 1.0) {
        return Err(ConfigValidationError::GateProbabilityOutOfRange(gp));
    }
    if cfg.association.hypothesis_depth == 0 {
        return Err(ConfigValidationError::HypothesisDepthZero);
    }
    if cfg.association.hypothesis_cap == 0 {
        return Err(ConfigValidationError::HypothesisCapZero);
    }

    if cfg.lifecycle.confirm_obs_count == 0 {
        return Err(ConfigValidationError::ConfirmObsCountZero);
    }
    if cfg.lifecycle.coasting_timeout_s <= 0.0 {
        return Err(ConfigValidationError::CoastingTimeoutNonPositive);
    }
    if cfg.lifecycle.fast_confirm_obs_count == 0 {
        return Err(ConfigValidationError::FastConfirmObsCountZero);
    }
    let ft = cfg.lifecycle.fast_confirm_trust_threshold;
    if ft <= 1.0 && !(ft > 0.0 && ft <= 1.0) {
        return Err(ConfigValidationError::FastConfirmTrustOutOfRange(ft));
    }

    if cfg.correlation.async_cadence_ms == 0 {
        return Err(ConfigValidationError::CorrelationCadenceZero);
    }

    if cfg.oosm.replay_window_s <= 0.0 {
        return Err(ConfigValidationError::OosmReplayWindowNonPositive);
    }

    Ok(())
}

fn validate_sector_geometry(id: &str, g: &SectorGeometry) -> Result<(), ConfigValidationError> {
    match g {
        SectorGeometry::EnuAxisAlignedBox {
            min_east_m,
            min_north_m,
            max_east_m,
            max_north_m,
        } => {
            if min_east_m >= max_east_m || min_north_m >= max_north_m {
                return Err(ConfigValidationError::InvalidSectorGeometry(id.to_string()));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::schema::{
        AssociationConfig, CorrelationConfig, EngineConfig, EnuOrigin, FusionFrame, FusionFrameKind,
        LifecycleConfig, OosmConfig, OperatorReviewConfig, SiteConfig,
    };
    use crate::contracts::ReviewMode;

    fn minimal_valid() -> EngineConfig {
        EngineConfig {
            schema_version: "fusion-engine-config-v1.0".to_string(),
            site: SiteConfig {
                id: "site-a".to_string(),
                fusion_frame: FusionFrame {
                    kind: FusionFrameKind::Enu,
                    origin: Some(EnuOrigin {
                        lat_deg: 51.5,
                        lon_deg: -0.12,
                        alt_m: 30.0,
                    }),
                },
            },
            sectors: vec![],
            sensors: vec![],
            association: AssociationConfig {
                gate_probability: 0.9999,
                hypothesis_depth: 6,
                hypothesis_cap: 100,
            },
            lifecycle: LifecycleConfig {
                confirm_obs_count: 3,
                coasting_timeout_s: 15.0,
                fast_confirm_trust_threshold: 1.01,
                fast_confirm_obs_count: 1,
            },
            correlation: CorrelationConfig {
                async_cadence_ms: 500,
            },
            oosm: OosmConfig {
                replay_window_s: 2.0,
                ..Default::default()
            },
            operator_review: OperatorReviewConfig {
                default_mode: ReviewMode::Optional,
            },
        }
    }

    #[test]
    fn minimal_valid_passes() {
        assert!(validate_engine_config(&minimal_valid()).is_ok());
    }

    #[test]
    fn empty_site_id() {
        let mut c = minimal_valid();
        c.site.id = String::new();
        assert_eq!(
            validate_engine_config(&c),
            Err(ConfigValidationError::EmptySiteId)
        );
    }

    #[test]
    fn enu_without_origin() {
        let mut c = minimal_valid();
        c.site.fusion_frame.origin = None;
        assert_eq!(
            validate_engine_config(&c),
            Err(ConfigValidationError::EnuOriginRequired)
        );
    }

    #[test]
    fn gate_probability_bounds() {
        let mut c = minimal_valid();
        c.association.gate_probability = 1.0;
        assert!(matches!(
            validate_engine_config(&c),
            Err(ConfigValidationError::GateProbabilityOutOfRange(_))
        ));
        c.association.gate_probability = 0.0;
        assert!(matches!(
            validate_engine_config(&c),
            Err(ConfigValidationError::GateProbabilityOutOfRange(_))
        ));
    }

    #[test]
    fn invalid_sector_box_rejected() {
        use crate::config::schema::{SectorDef, SectorGeometry};
        let mut c = minimal_valid();
        c.sectors = vec![SectorDef {
            id: "bad".to_string(),
            geometry: SectorGeometry::EnuAxisAlignedBox {
                min_east_m: 10.0,
                min_north_m: 0.0,
                max_east_m: 5.0,
                max_north_m: 1.0,
            },
        }];
        assert_eq!(
            validate_engine_config(&c),
            Err(ConfigValidationError::InvalidSectorGeometry("bad".to_string()))
        );
    }
}

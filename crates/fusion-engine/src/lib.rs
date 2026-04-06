//! Fusion and association engine — MVP scaffolding (see `docs/fusion-engine/`).
//!
//! Pipeline stages are stubbed; ingress validation and contracts are functional.

pub mod association;
pub mod config;
pub mod contracts;
pub mod correlation;
pub mod diagnostics;
pub mod estimation;
pub mod frames;
pub mod ingress;
pub mod lifecycle;
pub mod models;
pub mod policy;
pub mod replay;

pub use config::EngineConfig;
pub use contracts::{
    AssociationContext, AssociationResult, CanonicalTrackSummary, CorrelationContext,
    CorrelationResult, EoirMeasurement, FrameRef, FusionContext, Innovation, LocalTrack,
    Measurement, MeasurementVector, ObservationEnvelope, OcclusionAssessment, Quality,
    RadarMeasurement, SensorModality, StateVector, TelemetryMeasurement, TrackState, WorldEvent,
    WorldEventKind, WorldSnapshot,
};

/// Bounded association solver interface (MHT implementation in later phases).
pub trait AssociationSolver {
    fn solve(
        &self,
        tracks: &[TrackState],
        observations: &[ObservationEnvelope],
        ctx: &AssociationContext,
    ) -> AssociationResult;
}

/// State prediction / update (UKF implementation in later phases).
pub trait StateEstimator {
    fn predict(&self, state: &TrackState, dt_s: f64) -> TrackState;
    fn update(&self, state: &TrackState, obs: &ObservationEnvelope) -> TrackState;
}

/// Modality-specific measurement model.
pub trait MeasurementModel {
    fn supports(&self, obs: &ObservationEnvelope) -> bool;
    fn predict_measurement(&self, state: &StateVector) -> MeasurementVector;
    fn innovation(&self, state: &TrackState, obs: &ObservationEnvelope) -> Innovation;
}

/// Pluggable occlusion evidence for lifecycle transitions.
pub trait OcclusionEvidenceProvider {
    fn assess(&self, track: &TrackState, ctx: &FusionContext) -> OcclusionAssessment;
}

/// Cross-sensor correlation strategy (async mode in MVP).
pub trait CorrelationMode {
    fn correlate(&self, tracks: &[LocalTrack], ctx: &CorrelationContext) -> CorrelationResult;
}

/// Top-level errors from the fusion façade.
#[derive(Debug, thiserror::Error)]
pub enum FusionError {
    #[error(transparent)]
    Validation(#[from] ingress::ValidationError),
}

/// Owns configuration and will orchestrate pipeline stages.
pub struct FusionEngine {
    config: EngineConfig,
}

impl FusionEngine {
    #[must_use]
    pub fn new(config: EngineConfig) -> Self {
        Self { config }
    }

    #[must_use]
    pub fn config(&self) -> &EngineConfig {
        &self.config
    }

    /// Run ingress validation and sector routing; downstream stages return no events yet.
    pub fn ingest(&mut self, obs: ObservationEnvelope) -> Result<Vec<WorldEvent>, FusionError> {
        ingress::validate_envelope(&obs)?;
        let _sector = ingress::sector_for_observation(&self.config, &obs);
        let _ = _sector;
        Ok(Vec::new())
    }
}

impl Default for FusionEngine {
    fn default() -> Self {
        Self::new(EngineConfig::default())
    }
}

#[cfg(test)]
mod trait_smoke {
    use super::*;
    use crate::contracts::{
        AssociationContext, AssociationResult, CorrelationContext, CorrelationResult,
        FusionContext, Innovation, LocalTrack, MeasurementVector, ObservationEnvelope,
        OcclusionAssessment, StateVector, TrackState,
    };

    struct NullPipeline;

    impl AssociationSolver for NullPipeline {
        fn solve(
            &self,
            _tracks: &[TrackState],
            _observations: &[ObservationEnvelope],
            _ctx: &AssociationContext,
        ) -> AssociationResult {
            AssociationResult::default()
        }
    }

    impl StateEstimator for NullPipeline {
        fn predict(&self, state: &TrackState, _dt_s: f64) -> TrackState {
            state.clone()
        }

        fn update(&self, state: &TrackState, _obs: &ObservationEnvelope) -> TrackState {
            state.clone()
        }
    }

    impl MeasurementModel for NullPipeline {
        fn supports(&self, _obs: &ObservationEnvelope) -> bool {
            true
        }

        fn predict_measurement(&self, _state: &StateVector) -> MeasurementVector {
            MeasurementVector::default()
        }

        fn innovation(&self, _state: &TrackState, _obs: &ObservationEnvelope) -> Innovation {
            Innovation::default()
        }
    }

    impl OcclusionEvidenceProvider for NullPipeline {
        fn assess(&self, _track: &TrackState, _ctx: &FusionContext) -> OcclusionAssessment {
            OcclusionAssessment::default()
        }
    }

    impl CorrelationMode for NullPipeline {
        fn correlate(
            &self,
            _tracks: &[LocalTrack],
            _ctx: &CorrelationContext,
        ) -> CorrelationResult {
            CorrelationResult::default()
        }
    }

    #[test]
    fn null_pipeline_traits_compile() {
        let _ = NullPipeline;
    }
}

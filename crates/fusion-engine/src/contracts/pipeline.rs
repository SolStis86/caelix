//! Stub pipeline types for trait bounds (real state vectors land in later phases).

use serde::{Deserialize, Serialize};

/// Placeholder track state for association / estimation traits.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackState {
    pub track_id: String,
}

/// Context passed into association solvers.
#[derive(Debug, Clone, Default)]
pub struct AssociationContext;

/// Output of association (hypothesis selection — stub).
#[derive(Debug, Clone, Default)]
pub struct AssociationResult;

/// Kinematic / filter state vector placeholder.
#[derive(Debug, Clone, Default)]
pub struct StateVector;

/// Measurement vector in sensor space (placeholder).
#[derive(Debug, Clone, Default)]
pub struct MeasurementVector;

/// Innovation from a predicted measurement (placeholder).
#[derive(Debug, Clone, Default)]
pub struct Innovation;

/// Fusion-wide context for occlusion helpers.
#[derive(Debug, Clone, Default)]
pub struct FusionContext;

/// Occlusion assessment from policy/providers.
#[derive(Debug, Clone, Default)]
pub struct OcclusionAssessment;

/// Local track before system-level correlation.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LocalTrack {
    pub local_track_id: String,
}

/// Correlation-stage context.
#[derive(Debug, Clone, Default)]
pub struct CorrelationContext;

/// Correlation output (stub).
#[derive(Debug, Clone, Default)]
pub struct CorrelationResult;

//! Domain types for association, estimation, correlation, and occlusion.

use crate::contracts::entity_class::EntityClass;
use crate::contracts::observation::SensorModality;
use crate::contracts::track_lifecycle::TrackLifecycleState;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// Parent / provenance links for merge and replay.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackLineage {
    #[serde(default)]
    pub parent_track_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_observation_id: Option<String>,
}

/// Kinematic state in ENU (position + velocity), metres / m/s.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KinematicEnu {
    pub position_m: [f64; 3],
    pub velocity_mps: [f64; 3],
}

/// Class-specific state representation (Wave 1 classes share kinematic core).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "entityClass", rename_all = "snake_case")]
pub enum StateVector {
    Aircraft(KinematicEnu),
    Drone(KinematicEnu),
    AerialMunition(KinematicEnu),
}

impl StateVector {
    #[must_use]
    pub fn entity_class(&self) -> EntityClass {
        match self {
            StateVector::Aircraft(_) => EntityClass::Aircraft,
            StateVector::Drone(_) => EntityClass::Drone,
            StateVector::AerialMunition(_) => EntityClass::AerialMunition,
        }
    }
}

fn cov_identity_6_vec() -> Vec<f64> {
    let mut c = vec![0.0_f64; 36];
    for i in 0..6 {
        c[i * 6 + i] = 1.0;
    }
    c
}

/// Local or canonical track state for estimation and association.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackState {
    pub track_id: String,
    pub entity_class: EntityClass,
    pub lifecycle_state: TrackLifecycleState,
    #[serde(with = "time::serde::rfc3339")]
    pub last_update_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    pub sector_id: String,
    pub state_vector: StateVector,
    /// 6×6 covariance (position+velocity ENU), row-major (36 elements).
    #[serde(default = "cov_identity_6_vec")]
    pub covariance_6: Vec<f64>,
    pub confidence: f32,
    pub trust_summary: f32,
    #[serde(default)]
    pub contributing_sensor_ids: Vec<String>,
    #[serde(default)]
    pub lineage: TrackLineage,
}

/// Inputs for an association solve at a sector / time.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssociationContext {
    pub sector_id: String,
    pub site_id: String,
    #[serde(with = "time::serde::rfc3339")]
    pub scan_time: OffsetDateTime,
    #[serde(default)]
    pub config_snapshot_id: String,
}

/// Single observation-to-track assignment.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssociationAssignment {
    pub observation_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_id: Option<String>,
    #[serde(default)]
    pub is_new_track: bool,
}

/// Association / MHT output.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssociationResult {
    #[serde(with = "time::serde::rfc3339")]
    pub decided_at: OffsetDateTime,
    #[serde(default)]
    pub assignments: Vec<AssociationAssignment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hypothesis_id: Option<String>,
}

impl Default for AssociationResult {
    fn default() -> Self {
        Self {
            decided_at: OffsetDateTime::UNIX_EPOCH,
            assignments: vec![],
            hypothesis_id: None,
        }
    }
}

/// Predicted measurement in sensor space (modality-specific layout).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeasurementVector {
    #[serde(default)]
    pub elements: Vec<f64>,
}

/// Innovation from a measurement update.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Innovation {
    #[serde(default)]
    pub residual: Vec<f64>,
    pub innovation_covariance_trace: f64,
    #[serde(with = "time::serde::rfc3339")]
    pub computed_at: OffsetDateTime,
}

impl Default for Innovation {
    fn default() -> Self {
        Self {
            residual: vec![],
            innovation_covariance_trace: 0.0,
            computed_at: OffsetDateTime::UNIX_EPOCH,
        }
    }
}

/// Fusion-wide context for occlusion helpers.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FusionContext {
    pub site_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sector_id: Option<String>,
}

/// Occlusion assessment from policy / providers.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OcclusionAssessment {
    #[serde(default)]
    pub is_occluded: bool,
    #[serde(default)]
    pub confidence: f32,
    #[serde(default)]
    pub evidence: String,
}

/// Local track before system-level correlation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalTrack {
    pub local_track_id: String,
    pub modality: SensorModality,
    pub sector_id: String,
    pub state: TrackState,
}

/// Cross-sensor correlation pass context.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrelationContext {
    pub site_id: String,
    #[serde(with = "time::serde::rfc3339")]
    pub correlation_time: OffsetDateTime,
}

/// One canonical merge proposal.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrelationMerge {
    pub canonical_track_id: String,
    #[serde(default)]
    pub local_track_ids: Vec<String>,
    pub score: f64,
}

/// Correlation output.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrelationResult {
    #[serde(with = "time::serde::rfc3339")]
    pub decided_at: OffsetDateTime,
    #[serde(default)]
    pub merges: Vec<CorrelationMerge>,
}

impl Default for CorrelationResult {
    fn default() -> Self {
        Self {
            decided_at: OffsetDateTime::UNIX_EPOCH,
            merges: vec![],
        }
    }
}

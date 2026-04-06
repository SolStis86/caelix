//! Configuration domain sketches (JSON-serializable).

use serde::{Deserialize, Serialize};

/// ENU reference origin for fusion frame.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnuOrigin {
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub alt_m: f64,
}

/// Fusion frame declaration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FusionFrame {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<EnuOrigin>,
}

/// Site-level configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteConfig {
    pub id: String,
    pub fusion_frame: FusionFrame,
}

/// Static spatial sector definition (bounds TBD in later phases).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectorDef {
    pub id: String,
    #[serde(default)]
    pub bounds: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorConfig {
    pub id: String,
    pub modality: String,
    #[serde(default)]
    pub baseline_trust_score: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calibration_bundle_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssociationConfig {
    #[serde(default = "default_gate_probability")]
    pub gate_probability: f64,
    #[serde(default = "default_hypothesis_depth")]
    pub hypothesis_depth: u32,
    #[serde(default = "default_hypothesis_cap")]
    pub hypothesis_cap: u32,
}

fn default_gate_probability() -> f64 {
    0.9999
}

fn default_hypothesis_depth() -> u32 {
    6
}

fn default_hypothesis_cap() -> u32 {
    100
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LifecycleConfig {
    #[serde(default = "default_confirm_obs_count")]
    pub confirm_obs_count: u32,
    #[serde(default = "default_coast_s")]
    pub coasting_timeout_s: f64,
}

fn default_confirm_obs_count() -> u32 {
    3
}

fn default_coast_s() -> f64 {
    15.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrelationConfig {
    #[serde(default = "default_correlation_cadence_ms")]
    pub async_cadence_ms: u64,
}

fn default_correlation_cadence_ms() -> u64 {
    500
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OosmConfig {
    #[serde(default = "default_oosm_replay_s")]
    pub replay_window_s: f64,
}

fn default_oosm_replay_s() -> f64 {
    2.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperatorReviewConfig {
    #[serde(default = "default_review_mode")]
    pub default_mode: String,
}

fn default_review_mode() -> String {
    "optional".to_string()
}

/// Top-level engine configuration (Phase 0 JSON bundle).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineConfig {
    #[serde(default = "default_schema_version")]
    pub schema_version: String,
    pub site: SiteConfig,
    #[serde(default)]
    pub sectors: Vec<SectorDef>,
    #[serde(default)]
    pub sensors: Vec<SensorConfig>,
    #[serde(default)]
    pub association: AssociationConfig,
    #[serde(default)]
    pub lifecycle: LifecycleConfig,
    #[serde(default)]
    pub correlation: CorrelationConfig,
    #[serde(default)]
    pub oosm: OosmConfig,
    #[serde(default)]
    pub operator_review: OperatorReviewConfig,
}

fn default_schema_version() -> String {
    "fusion-engine-config-v1.0".to_string()
}

impl Default for AssociationConfig {
    fn default() -> Self {
        Self {
            gate_probability: default_gate_probability(),
            hypothesis_depth: default_hypothesis_depth(),
            hypothesis_cap: default_hypothesis_cap(),
        }
    }
}

impl Default for LifecycleConfig {
    fn default() -> Self {
        Self {
            confirm_obs_count: default_confirm_obs_count(),
            coasting_timeout_s: default_coast_s(),
        }
    }
}

impl Default for CorrelationConfig {
    fn default() -> Self {
        Self {
            async_cadence_ms: default_correlation_cadence_ms(),
        }
    }
}

impl Default for OosmConfig {
    fn default() -> Self {
        Self {
            replay_window_s: default_oosm_replay_s(),
        }
    }
}

impl Default for OperatorReviewConfig {
    fn default() -> Self {
        Self {
            default_mode: default_review_mode(),
        }
    }
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            schema_version: default_schema_version(),
            site: SiteConfig {
                id: "site-01".to_string(),
                fusion_frame: FusionFrame {
                    kind: "ENU".to_string(),
                    origin: None,
                },
            },
            sectors: vec![],
            sensors: vec![],
            association: AssociationConfig::default(),
            lifecycle: LifecycleConfig::default(),
            correlation: CorrelationConfig::default(),
            oosm: OosmConfig::default(),
            operator_review: OperatorReviewConfig::default(),
        }
    }
}

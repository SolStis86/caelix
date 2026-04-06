//! Configuration domain (JSON-serializable).

use crate::contracts::{ReviewMode, SensorModality};
use serde::{Deserialize, Serialize};

/// Supported fusion coordinate frame kinds for the site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum FusionFrameKind {
    Enu,
}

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
    pub kind: FusionFrameKind,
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

/// MVP sector geometry: axis-aligned box in site ENU (east/north metres; up ignored).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SectorGeometry {
    #[serde(rename = "enuAxisAlignedBox", rename_all = "camelCase")]
    EnuAxisAlignedBox {
        min_east_m: f64,
        min_north_m: f64,
        max_east_m: f64,
        max_north_m: f64,
    },
}

/// Static spatial sector definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectorDef {
    pub id: String,
    pub geometry: SectorGeometry,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorConfig {
    pub id: String,
    #[serde(default)]
    pub modality: SensorModality,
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
    /// When combined trust is **≥** this threshold (and threshold ≤ 1.0), use `fast_confirm_obs_count` instead of `confirm_obs_count`.
    /// Values **> 1.0** disable the fast path.
    #[serde(default = "default_fast_confirm_trust_threshold")]
    pub fast_confirm_trust_threshold: f32,
    #[serde(default = "default_fast_confirm_obs_count")]
    pub fast_confirm_obs_count: u32,
}

fn default_confirm_obs_count() -> u32 {
    3
}

fn default_coast_s() -> f64 {
    15.0
}

fn default_fast_confirm_trust_threshold() -> f32 {
    1.01
}

fn default_fast_confirm_obs_count() -> u32 {
    1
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

/// How to treat measurements that arrive late relative to the track timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum OosmMode {
    /// Buffer and deterministically replay inside `replay_window_s`.
    #[default]
    #[serde(rename = "bufferedReplay")]
    BufferedReplay,
    /// Accept a single approximate update when outside the replay window.
    #[serde(rename = "approximate")]
    Approximate,
    /// Drop late measurements but retain an evidence record for diagnostics.
    #[serde(rename = "discardWithEvidence")]
    DiscardWithEvidence,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OosmConfig {
    #[serde(default = "default_oosm_replay_s")]
    pub replay_window_s: f64,
    #[serde(default)]
    pub mode: OosmMode,
}

fn default_oosm_replay_s() -> f64 {
    2.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperatorReviewConfig {
    #[serde(default)]
    pub default_mode: ReviewMode,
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
            fast_confirm_trust_threshold: default_fast_confirm_trust_threshold(),
            fast_confirm_obs_count: default_fast_confirm_obs_count(),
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
            mode: OosmMode::default(),
        }
    }
}

impl Default for OperatorReviewConfig {
    fn default() -> Self {
        Self {
            default_mode: ReviewMode::default(),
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
                    kind: FusionFrameKind::Enu,
                    origin: Some(EnuOrigin {
                        lat_deg: 0.0,
                        lon_deg: 0.0,
                        alt_m: 0.0,
                    }),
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

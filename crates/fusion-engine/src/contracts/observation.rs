//! Ingress contract: [`ObservationEnvelope`] and related types.
//!
//! Field naming follows JSON `camelCase` per the fusion-engine data contracts doc.
//! Use `metadata` for loose adapter annotations; use `extensions` for typed blocks.

use super::extensions::ObservationExtension;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// Sensor modality for routing and measurement-model selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SensorModality {
    #[default]
    Radar,
    Eoir,
    #[serde(rename = "adsb", alias = "telemetry")]
    Telemetry,
    #[serde(other)]
    Unknown,
}

/// Reference frame for an observation prior to ENU normalization.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FrameRef {
    #[serde(rename = "sensor_local")]
    SensorLocal {
        #[serde(rename = "sensorMountId")]
        sensor_mount_id: String,
    },
    #[serde(rename = "enu")]
    Enu {
        #[serde(rename = "siteId")]
        site_id: String,
    },
    #[serde(rename = "wgs84")]
    Wgs84 {
        latitude_deg: f64,
        longitude_deg: f64,
        altitude_m: f64,
    },
    #[serde(rename = "ecef")]
    Ecef {
        x_m: f64,
        y_m: f64,
        z_m: f64,
    },
}

/// Observation quality summary from the adapter or preprocessor.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Quality {
    pub score: f32,
    #[serde(default)]
    pub degraded: bool,
}

/// Sparse radar measurement payload.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RadarMeasurement {
    pub range_m: Option<f64>,
    pub azimuth_rad: Option<f64>,
    pub elevation_rad: Option<f64>,
    pub range_rate_mps: Option<f64>,
    pub snr_db: Option<f64>,
}

/// Sparse EO/IR measurement payload.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EoirMeasurement {
    pub azimuth_rad: Option<f64>,
    pub elevation_rad: Option<f64>,
    pub bbox: Option<[f64; 4]>,
    pub depth_estimate_m: Option<f64>,
}

/// ADS-B / telemetry measurement payload.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryMeasurement {
    pub latitude_deg: Option<f64>,
    pub longitude_deg: Option<f64>,
    pub altitude_m: Option<f64>,
    pub position_enu_m: Option<[f64; 3]>,
    pub velocity_enu_mps: Option<[f64; 3]>,
    pub heading_deg: Option<f64>,
    pub callsign: Option<String>,
    pub platform_id: Option<String>,
    pub stale: Option<bool>,
}

/// Modality-specific sparse measurement body.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Measurement {
    #[serde(rename = "radar")]
    Radar(RadarMeasurement),
    #[serde(rename = "eoir")]
    Eoir(EoirMeasurement),
    #[serde(rename = "adsb", alias = "telemetry")]
    Telemetry(TelemetryMeasurement),
}

/// Stable ingress envelope for fusion.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObservationEnvelope {
    #[serde(default = "default_schema_version")]
    pub schema_version: String,
    pub observation_id: String,
    pub sensor_id: String,
    pub sensor_modality: SensorModality,
    #[serde(with = "time::serde::rfc3339")]
    pub observed_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub ingested_at: OffsetDateTime,
    pub frame_ref: FrameRef,
    pub measurement: Measurement,
    pub quality: Quality,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trust_score: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform_chain_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<ObservationExtension>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classification_hypotheses: Option<Vec<serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_latency_ms: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calibration_bundle_version: Option<String>,
    /// Optional east/north/up hint in site ENU (metres) for static sector routing when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position_hint_enu_m: Option<[f64; 3]>,
}

fn default_schema_version() -> String {
    "observation-envelope-v1.0".to_string()
}

impl ObservationEnvelope {
    /// Sort key for deterministic replay ordering: `(observed_at, observation_id)`.
    #[must_use]
    pub fn sort_key(&self) -> (OffsetDateTime, &str) {
        (self.observed_at, self.observation_id.as_str())
    }
}

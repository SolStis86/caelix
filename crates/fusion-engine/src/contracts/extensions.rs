//! Typed observation extensions (reserved kinds for pipeline stages).
//!
//! `metadata` on [`super::ObservationEnvelope`](super::ObservationEnvelope) stays loose;
//! use extensions for versioned, matchable payloads.

use serde::{Deserialize, Serialize};

/// Versioned extension block (externally tagged for clear serde).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "extensionKind", rename_all = "camelCase")]
pub enum ObservationExtension {
    #[serde(rename = "trustProvenance")]
    TrustProvenance {
        #[serde(default = "default_extension_version")]
        version: u32,
        #[serde(default)]
        source: String,
        #[serde(default)]
        score: f32,
    },
    #[serde(rename = "calibrationProvenance")]
    CalibrationProvenance {
        #[serde(default = "default_extension_version")]
        version: u32,
        #[serde(default)]
        bundle_id: String,
    },
    #[serde(rename = "occlusionHint")]
    OcclusionHint {
        #[serde(default = "default_extension_version")]
        version: u32,
        #[serde(default)]
        zone_id: String,
        #[serde(default)]
        confidence: f32,
    },
    #[serde(rename = "signatureHook")]
    SignatureHook {
        #[serde(default = "default_extension_version")]
        version: u32,
        #[serde(default)]
        ref_id: String,
    },
    #[serde(rename = "clientAnnotation")]
    ClientAnnotation {
        #[serde(default = "default_extension_version")]
        version: u32,
        #[serde(default)]
        note: String,
    },
}

fn default_extension_version() -> u32 {
    1
}

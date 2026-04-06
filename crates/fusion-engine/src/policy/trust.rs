//! Effective trust for policy (sensor baseline + observation override).

use crate::config::EngineConfig;
use crate::contracts::ObservationEnvelope;

/// Baseline from matching [`SensorConfig`](crate::config::SensorConfig), then optional observation override.
#[must_use]
pub fn combined_trust(cfg: &EngineConfig, obs: &ObservationEnvelope) -> f32 {
    let base = cfg
        .sensors
        .iter()
        .find(|s| s.id == obs.sensor_id)
        .map(|s| s.baseline_trust_score)
        .unwrap_or(0.85);
    obs.trust_score.unwrap_or(base)
}

/// Legacy bucket placeholder for future health-weighted trust.
#[derive(Debug, Clone, Default)]
pub struct TrustPolicy {
    pub baseline_trust: f32,
}

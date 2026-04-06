//! Trust inputs for confirmation and policy (MVP heuristics).

use crate::config::EngineConfig;
use crate::contracts::ObservationEnvelope;

/// MVP **effective-trust heuristic** for hit thresholds — not a full precision-trust re-score.
///
/// Combines:
/// - sensor [`baseline_trust_score`](crate::config::SensorConfig::baseline_trust_score) when no observation override exists;
/// - optional `trust_score` on the envelope when the adapter supplies one;
/// - a small penalty when [`Quality::degraded`](crate::contracts::Quality::degraded) is set.
///
/// Future work: provenance chains, health-weighted baselines, and calibrated fusion precision.
#[must_use]
pub fn effective_trust_heuristic(cfg: &EngineConfig, obs: &ObservationEnvelope) -> f32 {
    let base = cfg
        .sensors
        .iter()
        .find(|s| s.id == obs.sensor_id)
        .map(|s| s.baseline_trust_score)
        .unwrap_or(0.85);
    let t = obs.trust_score.unwrap_or(base);
    let penalized = if obs.quality.degraded {
        t * 0.85
    } else {
        t
    };
    penalized.clamp(0.0, 1.0)
}

/// Legacy bucket placeholder for future health-weighted trust.
#[derive(Debug, Clone, Default)]
pub struct TrustPolicy {
    pub baseline_trust: f32,
}

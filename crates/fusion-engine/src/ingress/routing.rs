//! Static sector routing (MVP: first configured sector or `"default"`).

use crate::config::EngineConfig;
use crate::contracts::ObservationEnvelope;

/// Resolve sector id for an observation using site configuration.
#[must_use]
pub fn sector_for_observation(config: &EngineConfig, _obs: &ObservationEnvelope) -> String {
    config
        .sectors
        .first()
        .map(|s| s.id.clone())
        .unwrap_or_else(|| "default".to_string())
}

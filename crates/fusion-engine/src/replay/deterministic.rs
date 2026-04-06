//! Deterministic ordering and replay controls.
//!
//! Observations must be sequenced explicitly for replay: sort key is
//! `(observed_at, observation_id)` so ties break stably across runs.

use crate::contracts::ObservationEnvelope;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// Determinism / RNG seed bundle for replay runs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeterminismConfig {
    pub seed: u64,
    #[serde(default = "default_ordering")]
    pub ordering: String,
}

fn default_ordering() -> String {
    "observed_at_then_observation_id".to_string()
}

impl Default for DeterminismConfig {
    fn default() -> Self {
        Self {
            seed: 0,
            ordering: default_ordering(),
        }
    }
}

/// Ordering key for [`ObservationEnvelope`]: time first, then lexicographic id.
#[must_use]
pub fn observation_order_key(obs: &ObservationEnvelope) -> (time::OffsetDateTime, &str) {
    (obs.observed_at, obs.observation_id.as_str())
}

/// Compare two observations using the deterministic replay ordering.
#[must_use]
pub fn cmp_observations(a: &ObservationEnvelope, b: &ObservationEnvelope) -> Ordering {
    observation_order_key(a).cmp(&observation_order_key(b))
}

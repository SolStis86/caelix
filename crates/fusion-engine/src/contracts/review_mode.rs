//! Operator review mode (shared by config and world events).

use serde::{Deserialize, Serialize};

/// How strictly operator review is applied for gated actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ReviewMode {
    #[default]
    Optional,
    Recommended,
    Mandatory,
}

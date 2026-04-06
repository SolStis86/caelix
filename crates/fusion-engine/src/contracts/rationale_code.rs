//! Machine-readable rationale codes for world events (UI may still use string summaries).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RationaleCode {
    #[default]
    Unspecified,
    RadarEnuCv,
    LifecycleConfirmation,
    CoastingTimer,
    OperatorReviewGate,
    CorrelationMerge,
}

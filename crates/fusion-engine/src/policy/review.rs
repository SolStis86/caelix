//! Operator review gating.

use crate::config::schema::OperatorReviewConfig;
use crate::contracts::ReviewMode;

#[derive(Debug, Clone, Copy)]
pub struct ReviewPolicy {
    pub mode: ReviewMode,
}

impl ReviewPolicy {
    #[must_use]
    pub fn from_config(cfg: &OperatorReviewConfig) -> Self {
        Self {
            mode: cfg.default_mode,
        }
    }

    /// When true, automatic `TrackConfirmed` is suppressed; emit `OperatorReviewRequested` instead.
    #[must_use]
    pub fn confirmation_requires_review(&self) -> bool {
        matches!(self.mode, ReviewMode::Mandatory)
    }
}

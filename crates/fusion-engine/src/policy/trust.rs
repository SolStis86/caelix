//! Trust score influences (loaded from config / health inputs).

/// Trust policy bucket for gating and confirmation (stub).
#[derive(Debug, Clone, Default)]
pub struct TrustPolicy {
    pub baseline_trust: f32,
}

//! Deployment-specific policy that should not live inside algorithm modules.

pub mod occlusion;
pub mod review;
pub mod thresholds;
pub mod trust;

pub use occlusion::OcclusionPolicy;
pub use review::ReviewPolicy;
pub use thresholds::ThresholdPolicy;
pub use trust::TrustPolicy;

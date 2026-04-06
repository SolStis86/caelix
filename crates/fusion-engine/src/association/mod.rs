//! Gating and hypothesis management.

pub mod clustering;
pub mod gating;
pub mod hypothesis;
pub mod mht;
pub mod pruning;

pub use gating::{
    chi2_gate_threshold_3dof, position_mahalanobis_squared, SingleBestChi2Associator,
};

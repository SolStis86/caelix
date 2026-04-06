//! Metrics and debug traces.

pub mod metrics;
pub mod traces;

pub use metrics::FusionMetrics;
pub use traces::{DecisionRecord, DecisionTrace};

//! Transform chain types and minimal Wave-1 normalization interface.

use crate::contracts::FrameRef;
use serde::{Deserialize, Serialize};

/// Opaque transform / calibration lineage reference.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TransformChainVersion(pub String);

/// Identifies a coordinate frame in configuration.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FrameId(pub String);

/// Resolves observation frames toward ENU using site calibration (implemented in Phase 3+).
pub trait TransformPipeline {
    fn chain_version(&self) -> &TransformChainVersion;

    /// Whether this pipeline can normalize the given frame ref kind.
    fn supports_frame(&self, frame: &FrameRef) -> bool;
}

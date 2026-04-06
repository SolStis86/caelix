//! Transform chain types (full PROJ-style pipeline is out of scope for boilerplate).

use serde::{Deserialize, Serialize};

/// Opaque transform / calibration lineage reference.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TransformChainVersion(pub String);

/// Identifies a coordinate frame in configuration.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FrameId(pub String);

/// Future: resolve sensor frames to ENU using site calibration.
pub trait TransformPipeline {
    fn chain_version(&self) -> &TransformChainVersion;
}

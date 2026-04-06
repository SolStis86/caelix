//! Configuration schema and loading.

pub mod loader;
pub mod schema;
pub mod validation;

pub use loader::{from_json_reader, from_json_str, ConfigError};
pub use schema::{
    AssociationConfig, CorrelationConfig, EngineConfig, EnuOrigin, FusionFrame, FusionFrameKind,
    LifecycleConfig, OosmConfig, OosmMode, OperatorReviewConfig, SectorDef, SectorGeometry,
    SensorConfig, SiteConfig,
};
pub use validation::{validate_engine_config, ConfigValidationError};

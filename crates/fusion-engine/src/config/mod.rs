//! Configuration schema and loading.

pub mod loader;
pub mod schema;

pub use loader::{from_json_reader, from_json_str, ConfigError};
pub use schema::{
    AssociationConfig, CorrelationConfig, EngineConfig, EnuOrigin, FusionFrame, LifecycleConfig,
    OosmConfig, OperatorReviewConfig, SectorDef, SensorConfig, SiteConfig,
};

//! Load [`EngineConfig`] from JSON (YAML can be added when `serde_yaml` is introduced).

use crate::config::schema::EngineConfig;
use crate::config::validation::{validate_engine_config, ConfigValidationError};
use std::io::Read;
use thiserror::Error;

/// Errors loading or validating configuration.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Validation(#[from] ConfigValidationError),
}

/// Parse JSON configuration from a string and run semantic validation.
pub fn from_json_str(s: &str) -> Result<EngineConfig, ConfigError> {
    let c: EngineConfig = serde_json::from_str(s)?;
    validate_engine_config(&c)?;
    Ok(c)
}

/// Parse JSON configuration from any reader and run semantic validation.
pub fn from_json_reader<R: Read>(r: R) -> Result<EngineConfig, ConfigError> {
    let c: EngineConfig = serde_json::from_reader(r)?;
    validate_engine_config(&c)?;
    Ok(c)
}

//! Load [`EngineConfig`] from JSON (YAML can be added when `serde_yaml` is introduced).

use crate::config::schema::EngineConfig;
use std::io::Read;
use thiserror::Error;

/// Errors loading configuration.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Parse JSON configuration from a string.
pub fn from_json_str(s: &str) -> Result<EngineConfig, ConfigError> {
    let c: EngineConfig = serde_json::from_str(s)?;
    Ok(c)
}

/// Parse JSON configuration from any reader.
pub fn from_json_reader<R: Read>(r: R) -> Result<EngineConfig, ConfigError> {
    let c: EngineConfig = serde_json::from_reader(r)?;
    Ok(c)
}

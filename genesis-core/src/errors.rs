
use thiserror::Error;

/// Errors that can occur while loading and validating a scene.
#[derive(Debug, Error)]
pub enum GenesisError {
    #[error("Failed to read file: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Scene schema validation failed: {0}")]
    Schema(String),

    #[error("Invalid schema version: {0}")]
    InvalidVersion(String),

    #[error("Incompatible schema version: {0}")]
    IncompatibleVersion(String),

    #[error("Duplicate object ID: {0}")]
    DuplicateId(String),

    #[error("Invalid scene object '{object_id}': {reason}")]
    InvalidObject {
        object_id: String,
        reason: String,
    },

    #[error("Invalid asset path '{path}': {reason}")]
    InvalidAssetPath {
        path: String,
        reason: String,
    },

    #[error("Asset does not exist: {0}")]
    MissingAsset(String),
}

pub type GenesisResult<T> = Result<T, GenesisError>;

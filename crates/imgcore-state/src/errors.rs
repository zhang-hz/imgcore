#![allow(unused_imports, unused_variables, dead_code)]
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StateError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("UUID parse error: {0}")]
    Uuid(#[from] uuid::Error),
    #[error("preset not found: {0}")]
    PresetNotFound(uuid::Uuid),
    #[error("file not found: {0}")]
    FileNotFound(uuid::Uuid),
    #[error("state corrupted (version mismatch): expected {expected}, found {found}")]
    VersionMismatch { expected: u32, found: u32 },
    #[error("internal: {0}")]
    Internal(String),
}

pub type StateResult<T> = Result<T, StateError>;

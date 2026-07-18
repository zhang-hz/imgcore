use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Clone, Serialize, Deserialize)]
pub enum OpError {
    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("invalid parameter: {0}")]
    InvalidParam(String),

    #[error("I/O error: {0}")]
    IoError(String),

    #[error("internal error: {0}")]
    InternalError(String),

    #[error("plugin error code: {0}")]
    PluginError(i32),

    #[error("process not implemented")]
    NotImplemented,
}

#[derive(Debug, Error, PartialEq, Clone, Serialize, Deserialize)]
pub enum SchemaError {
    #[error("invalid JSON: {0}")]
    InvalidJson(String),

    #[error("type mismatch: expected {expected}, got {actual}")]
    TypeMismatch { expected: String, actual: String },

    #[error("validation error: {0}")]
    ValidationError(String),

    #[error("required field missing: {0}")]
    MissingField(String),
}

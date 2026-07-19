use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ColorError {
    #[error("invalid ICC profile ({name}): {reason}")]
    InvalidProfile { name: String, reason: String },
    #[error("color transform failed: {reason}")]
    Transform { reason: String },
    #[error("LUT parse error: {reason}")]
    LutParse { reason: String },
    #[error("LUT dimension {size} exceeded (max 256)")]
    LutDimensionExceeded { size: usize },
    #[error("memory allocation failed")]
    Memory,
}

pub type ColorResult<T> = std::result::Result<T, ColorError>;

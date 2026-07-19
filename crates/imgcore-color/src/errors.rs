use thiserror::Error;

#[derive(Debug, Error)]
pub enum ColorError {
    #[error("invalid ICC profile ({0}): {1}")]
    InvalidProfile(String, String),
    #[error("color transform failed: {0}")]
    Transform(String),
    #[error("LUT parse error: {0}")]
    LutParse(String),
    #[error("LUT dimension {0} exceeded (max 256)")]
    LutDimensionExceeded(usize),
    #[error("memory allocation failed")]
    Memory,
}

pub type ColorResult<T> = std::result::Result<T, ColorError>;

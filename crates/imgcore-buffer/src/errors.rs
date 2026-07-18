use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum ImageError {
    #[error("alignment must be a power of two, got {0}")]
    AlignmentNotPowerOfTwo(usize),

    #[error("pixel data length {actual} does not match expected {expected}")]
    PixelDataLengthMismatch { actual: usize, expected: usize },

    #[error("image dimensions cannot be zero")]
    ZeroDimension,

    #[error("ICC profile error: {0}")]
    IccError(String),

    #[error("color space conversion failed: {0}")]
    ColorspaceError(String),

    #[error("I/O error: {0}")]
    Io(String),
}

pub type ImageResult<T> = std::result::Result<T, ImageError>;

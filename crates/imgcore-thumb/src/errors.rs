use thiserror::Error;

#[derive(Debug, Error)]
pub enum ThumbError {
    #[error("decode error: {0}")]
    Decode(String),
    #[error("image error: {0}")]
    Image(#[from] imgcore_buffer::ImageError),
    #[error("image crate error: {0}")]
    ImageCrate(#[from] image::ImageError),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("out of memory at {0} bytes")]
    OutOfMemory(usize),
}

pub type ThumbResult<T> = Result<T, ThumbError>;

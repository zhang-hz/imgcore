#![allow(unused_imports, unused_variables, dead_code)]
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ThumbError {
    #[error("decode error: {0}")]
    Decode(String),
    #[error("image error: {0}")]
    Image(#[from] imgcore_buffer::ImageError),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("out of memory at {0} bytes")]
    OutOfMemory(usize),
}

pub type ThumbResult<T> = Result<T, ThumbError>;

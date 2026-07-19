use serde::{Deserialize, Serialize};
use thiserror::Error;

/// 格式 I/O 模块的错误类型。
///
/// 覆盖文件操作中所有可能的失败场景:文件不存、格式不支持、解码/编码失败等。
#[derive(Debug, Error, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum IoError {
    /// 文件不存在。
    #[error("file not found: {path}")]
    NotFound { path: String },
    /// 格式不被识别(魔数不匹配或扩展名不匹配)。
    #[error("format not recognized: {format}")]
    Unsupported { format: String },
    /// 期望格式与实际格式不匹配。
    #[error("format mismatch: expected {expected}, got {actual}")]
    FormatMismatch { expected: String, actual: String },
    /// 解码失败(格式内部错误)。
    #[error("{format} decode error: {reason}")]
    Decode {
        format: &'static str,
        reason: String,
    },
    /// 编码失败(格式内部错误)。
    #[error("{format} encode error: {reason}")]
    Encode {
        format: &'static str,
        reason: String,
    },
    /// 编码/解码参数无效。
    #[error("parameter invalid: {reason}")]
    InvalidParam { reason: String },
    /// 底层系统 I/O 错误。
    #[error("I/O error: {message} (kind: {kind:?}, os: {os_error:?})")]
    Io {
        message: String,
        kind: String,
        os_error: Option<i32>,
    },
    /// 内存分配失败(图像太大)。
    #[error("memory allocation failed")]
    Memory,
}

/// 便捷类型别名。
pub type IoResult<T> = std::result::Result<T, IoError>;

impl From<std::io::Error> for IoError {
    fn from(e: std::io::Error) -> Self {
        let os_error = e.raw_os_error();
        IoError::Io {
            message: e.to_string(),
            kind: format!("{:?}", e.kind()),
            os_error,
        }
    }
}

impl From<imgcore_buffer::ImageError> for IoError {
    fn from(e: imgcore_buffer::ImageError) -> Self {
        IoError::InvalidParam {
            reason: e.to_string(),
        }
    }
}

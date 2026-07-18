use thiserror::Error;

/// 图像处理相关的错误类型。
#[derive(Debug, Error, PartialEq)]
pub enum ImageError {
    /// 对齐值不是 2 的幂。参数为传入的对齐值。
    #[error("alignment must be a power of two, got {0}")]
    AlignmentNotPowerOfTwo(usize),

    /// 像素数据长度与预期不匹配。
    #[error("pixel data length {actual} does not match expected {expected}")]
    PixelDataLengthMismatch {
        /// 实际像素数据长度。
        actual: usize,
        /// 期望像素数据长度。
        expected: usize,
    },

    /// 图像尺寸为零(宽或高为 0)。
    #[error("image dimensions cannot be zero")]
    ZeroDimension,

    /// ICC profile 相关错误。
    #[error("ICC profile error: {0}")]
    IccError(String),

    /// 色彩空间转换或解析错误。
    #[error("color space conversion failed: {0}")]
    ColorspaceError(String),

    /// I/O 操作错误。
    #[error("I/O error: {0}")]
    Io(String),
}

/// 便捷的类型别名,使用 `ImageError` 作为错误类型。
pub type ImageResult<T> = std::result::Result<T, ImageError>;

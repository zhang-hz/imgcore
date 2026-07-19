#![allow(clippy::all)]
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// imgcore-color 模块的错误类型。
///
/// 涵盖 ICC profile 解析、色彩变换、LUT 解析和内存分配等环节的错误。
/// 使用 `thiserror` 派生 `Error` 并自动生成 Display 消息。
/// 支持 Serde 序列化（以标签化枚举表示）。
#[derive(Debug, Error, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ColorError {
    /// ICC profile 解析失败。
    ///
    /// `name` 标识是源 profile（`"src"`）还是目标 profile（`"dst"`）；
    /// `reason` 包含来自 lcms2 的具体错误描述。
    #[error("invalid ICC profile ({name}): {reason}")]
    InvalidProfile {
        /// Profile 角色标识："src" 或 "dst"。
        name: String,
        /// 来自 lcms2 的错误描述。
        reason: String,
    },

    /// 色彩变换创建或执行失败。
    ///
    /// 通常因 profile 方向不匹配、色彩空间不兼容等情况引发。
    #[error("color transform failed: {reason}")]
    Transform {
        /// 来自 lcms2 的错误描述。
        reason: String,
    },

    /// 3D LUT 解析错误（格式非法或内容损坏）。
    #[error("LUT parse error: {reason}")]
    LutParse {
        /// LUT 解析错误的描述。
        reason: String,
    },

    /// 3D LUT 维度超出上限（最大 256 格/维）。
    #[error("LUT dimension {size} exceeded (max 256)")]
    LutDimensionExceeded {
        /// 实际指定的 LUT 维度。
        size: usize,
    },

    /// 内存分配失败。
    #[error("memory allocation failed")]
    Memory,
}

/// `ColorError` 的便捷类型别名。
pub type ColorResult<T> = std::result::Result<T, ColorError>;

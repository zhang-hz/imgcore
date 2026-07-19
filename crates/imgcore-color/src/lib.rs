#![warn(missing_docs)]
//! imgcore-color: 色彩管理（ICC v4.4 + 3D LUT）。
//!
//! 基于 lcms2 引擎提供 ICC profile 解析、色彩空间转换和 3D LUT 处理能力。
//! 核心类型 `IccTransform` 支持任意两个 ICC profile 间的高精度浮点转换。

/// 色彩处理相关的错误类型。
pub mod errors;
/// 色域映射（rendering intent 处理）。
pub mod gamut;
/// 3D LUT 三线性插值。
pub mod interpolate;
/// 3D LUT 文件解析与数据结构。
pub mod lut;
/// ICC profile 色彩转换器（基于 lcms2）。
pub mod transform;

pub use errors::{ColorError, ColorResult};
pub use interpolate::tri_linear;
pub use lut::{CubeLut, Lut3D};
pub use transform::{ColorIntent, IccTransform};

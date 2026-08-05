//! imgcore-buffer:图像数据结构
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

/// 对齐内存分配器,用于行对齐的像素数据存储。
pub mod aligned;
/// 色彩空间标签枚举及转换方法。
pub mod color_space;
/// 图像处理相关的错误类型。
pub mod errors;
/// ICC profile 句柄(占位实现)。
pub mod icc;
/// 32 位浮点图像数据结构和相关函数。
pub mod image;
/// 图像分析接口(直方图、波形图、像素采样、区域统计)。
pub mod inspect;
/// EXIF 图像方向和预乘 Alpha 状态。
pub mod orientation;
/// 二维矩形区域定义。
pub mod rect;

pub use aligned::AlignedVec;
pub use color_space::ColorSpaceTag;
pub use errors::{ImageError, ImageResult};
pub use icc::IccProfile;
pub use image::{cow_clone_for_write, cow_clone_for_write_mut, ImageF32, SharedImage};
pub use inspect::{HistogramData, ImageInspector, PixelSample, RegionStats, WaveformData};
pub use orientation::{Orientation, PremultipliedAlpha};
pub use rect::Rect;

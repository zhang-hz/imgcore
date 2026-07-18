use serde::{Deserialize, Serialize};

/// EXIF 图像方向,描述图像相对于原始拍摄方向所需的旋转/翻转变换。
///
/// 该枚举的变体编号与 EXIF 规范中的方向标签 1-8 对应。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Orientation {
    /// 原始方向,无旋转或翻转(EXIF 标签 1)。
    #[default]
    Identity,
    /// 顺时针旋转 90 度(EXIF 标签 6)。
    Rotate90,
    /// 顺时针旋转 180 度(EXIF 标签 3)。
    Rotate180,
    /// 顺时针旋转 270 度(EXIF 标签 8)。
    Rotate270,
    /// 水平翻转(左右镜像,EXIF 标签 2)。
    FlipHorizontal,
    /// 垂直翻转(上下镜像,EXIF 标签 4)。
    FlipVertical,
    /// 沿主对角线转置(左上-右下),即旋转 90 度后水平翻转(EXIF 标签 5)。
    Transpose,
    /// 沿副对角线转置(右上-左下),即旋转 270 度后水平翻转(EXIF 标签 7)。
    Transverse,
}

/// 预乘 Alpha 状态,标识像素数据中 Alpha 通道是否预乘。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PremultipliedAlpha {
    /// 直通 Alpha(未预乘),Alpha 通道独立存储。
    #[default]
    Straight,
    /// 预乘 Alpha,RGB 通道已乘以 Alpha 值。
    Premultiplied,
}

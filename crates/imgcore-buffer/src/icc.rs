use crate::color_space::ColorSpaceTag;
use crate::errors::{ImageError, ImageResult};
use serde::{Deserialize, Serialize};

/// ICC profile 句柄：字节透传容器（audit F33 评估结论）。
///
/// 本类型不解析 ICC 内容：解码路径保存原始 ICC 字节、编码路径原样写出，
/// `tag` 字段仅标注关联的色彩空间。真实色彩转换由 imgcore-color 的
/// `IccTransform` 承担——它以原始字节直接构造 lcms2 `Profile`（transform.rs，
/// 已按标签分派真实 ICC，P1-H），不经本类型；当前无消费方需要在此解析
/// （真实解析接线需为 imgcore-buffer 引入 lcms2 依赖，与现状收益不匹配），
/// 保持字节透传。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct IccProfile {
    /// ICC profile 关联的色彩空间标签。
    pub tag: ColorSpaceTag,
    /// ICC profile 的原始字节数据(标准 ICC 文件格式)。
    pub bytes: Vec<u8>,
}

impl IccProfile {
    /// 创建一个空的 ICC profile,默认关联 sRGB 色彩空间。
    pub fn empty() -> Self {
        Self {
            tag: ColorSpaceTag::Srgb,
            bytes: Vec::new(),
        }
    }

    /// 从原始字节数据创建 ICC profile,并关联指定的色彩空间标签。
    pub fn from_bytes(tag: ColorSpaceTag, bytes: Vec<u8>) -> Self {
        Self { tag, bytes }
    }

    /// 判断 ICC profile 是否为空(无字节数据)。
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// 返回 ICC profile 的字节数。
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    /// 将 ICC profile 序列化为字节向量。
    ///
    /// # Errors
    /// 如果 ICC profile 为空(无字节数据),返回 `ImageError::IccError`。
    pub fn serialize(&self) -> ImageResult<Vec<u8>> {
        if self.bytes.is_empty() {
            return Err(ImageError::IccError(
                "cannot serialize empty ICC profile".into(),
            ));
        }
        Ok(self.bytes.clone())
    }

    /// 从字节切片反序列化 ICC profile。
    ///
    /// 字节透传存储（audit F33：无消费方需要本类型解析 ICC 内容——真实色彩
    /// 转换由 imgcore-color 的 lcms2 transform 以原始字节直接构造 Profile）。
    ///
    /// # Errors
    /// 如果字节切片为空,返回 `ImageError::IccError`。
    pub fn deserialize(_tag: ColorSpaceTag, bytes: &[u8]) -> ImageResult<Self> {
        if bytes.is_empty() {
            return Err(ImageError::IccError("ICC bytes empty".into()));
        }
        Ok(Self {
            tag: _tag,
            bytes: bytes.to_vec(),
        })
    }
}

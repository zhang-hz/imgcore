use crate::color_space::ColorSpaceTag;
use crate::errors::{ImageError, ImageResult};
use serde::{Deserialize, Serialize};

/// ICC profile 句柄的占位(stub)。后续 task 实装 lcms2 包装。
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
    /// # Errors
    /// 如果字节切片为空,返回 `ImageError::IccError`。
    pub fn deserialize(_tag: ColorSpaceTag, bytes: &[u8]) -> ImageResult<Self> {
        if bytes.is_empty() {
            return Err(ImageError::IccError("ICC bytes empty".into()));
        }
        // 实际 lcms2 解析在 SP2 task 实现(T11 之后接 lcms2).
        Ok(Self {
            tag: _tag,
            bytes: bytes.to_vec(),
        })
    }
}

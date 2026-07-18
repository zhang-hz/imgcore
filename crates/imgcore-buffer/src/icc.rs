use crate::color_space::ColorSpaceTag;
use crate::errors::{ImageError, ImageResult};
use serde::{Deserialize, Serialize};

/// ICC profile 句柄的占位(stub)。后续 task 实装 lcms2 包装。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct IccProfile {
    pub tag: ColorSpaceTag,
    pub bytes: Vec<u8>,
}

impl IccProfile {
    pub fn empty() -> Self {
        Self { tag: ColorSpaceTag::Srgb, bytes: Vec::new() }
    }

    pub fn from_bytes(tag: ColorSpaceTag, bytes: Vec<u8>) -> Self {
        Self { tag, bytes }
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn serialize(&self) -> ImageResult<Vec<u8>> {
        if self.bytes.is_empty() {
            return Err(ImageError::IccError(
                "cannot serialize empty ICC profile".into(),
            ));
        }
        Ok(self.bytes.clone())
    }

    pub fn deserialize(_tag: ColorSpaceTag, bytes: &[u8]) -> ImageResult<Self> {
        if bytes.is_empty() {
            return Err(ImageError::IccError("ICC bytes empty".into()));
        }
        // 实际 lcms2 解析在 SP2 task 实现(T11 之后接 lcms2).
        Ok(Self { tag: _tag, bytes: bytes.to_vec() })
    }
}

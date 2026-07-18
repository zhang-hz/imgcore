/// ICC profile 句柄的占位(stub)。后续 task 实装 lcms2 包装。
#[derive(Debug, Clone)]
pub struct IccProfile {
    pub tag: super::ColorSpaceTag,
    pub bytes: Vec<u8>,
}

impl IccProfile {
    pub fn empty() -> Self { Self { tag: super::ColorSpaceTag::Srgb, bytes: Vec::new() } }
    pub fn from_bytes(tag: super::ColorSpaceTag, bytes: Vec<u8>) -> Self { Self { tag, bytes } }
}

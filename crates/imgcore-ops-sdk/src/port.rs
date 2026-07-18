use imgcore_buffer::ColorSpaceTag;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PortMeta {
    pub name: String,
    pub channels: u8,
    pub color_space: ColorSpaceTag,
    pub optional: bool,
}

impl PortMeta {
    pub fn new(name: impl Into<String>, channels: u8, color_space: ColorSpaceTag) -> Self {
        Self { name: name.into(), channels, color_space, optional: false }
    }

    pub fn with_optional(mut self, optional: bool) -> Self {
        self.optional = optional;
        self
    }

    /// 源与目标端口是否兼容(允许通道一致 + color_space 转换路径存在)。
    /// 简化判断:相同 channels + 任意 color_space 可连接(转换由算子负责)。
    pub fn is_compatible_with(&self, source: &PortMeta) -> bool {
        self.channels == source.channels
    }
}

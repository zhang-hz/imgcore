use imgcore_buffer::ColorSpaceTag;
use serde::{Deserialize, Serialize};

/// 端口元信息，描述算子输入/输出端口的属性。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PortMeta {
    /// 端口名称。
    pub name: String,
    /// 端口通道数（例如 1=灰度, 3=RGB, 4=RGBA）。
    pub channels: u8,
    /// 端口期望的色彩空间。
    pub color_space: ColorSpaceTag,
    /// 端口是否可选（默认非可选）。
    pub optional: bool,
}

impl PortMeta {
    /// 创建新的端口元信息。
    ///
    /// # 参数
    /// * `name` — 端口名称。
    /// * `channels` — 端口通道数。
    /// * `color_space` — 端口色彩空间。
    pub fn new(name: impl Into<String>, channels: u8, color_space: ColorSpaceTag) -> Self {
        Self {
            name: name.into(),
            channels,
            color_space,
            optional: false,
        }
    }

    /// 设置端口是否为可选的，并返回自身（Builder 风格）。
    pub fn with_optional(mut self, optional: bool) -> Self {
        self.optional = optional;
        self
    }

    /// 判断源端口与目标端口是否兼容。
    ///
    /// 当前简化判断：仅要求通道数（`channels`）相同；
    /// 色彩空间转换由算子内部负责。
    pub fn is_compatible_with(&self, source: &PortMeta) -> bool {
        self.channels == source.channels
    }
}

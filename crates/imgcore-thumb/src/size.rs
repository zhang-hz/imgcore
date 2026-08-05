use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThumbnailSize {
    Tiny,
    Small,
    Medium,
    Large,
}

impl ThumbnailSize {
    /// 稳定的小写标签（磁盘缓存文件名、事件负载使用）。
    pub fn label(self) -> &'static str {
        match self {
            Self::Tiny => "tiny",
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }

    pub fn pixels(self) -> u32 {
        match self {
            Self::Tiny => 16,    // 16x16
            Self::Small => 64,   // 64x64
            Self::Medium => 256, // 256x256
            Self::Large => 1024, // 1024x1024
        }
    }

    pub fn approx_bytes(self) -> usize {
        let p = self.pixels() as usize;
        p * p * 4 * 4 // 4 channels * f32
    }
}

#![allow(unused_imports, unused_variables, dead_code)]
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

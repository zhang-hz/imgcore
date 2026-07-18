use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorSpaceTag {
    LinearRgb,
    Srgb,
    DisplayP3,
    ProPhotoRgb,
    Rec2020,
    Rec709,
    Lab,
    Custom,
}

impl ColorSpaceTag {
    pub fn is_linear(&self) -> bool {
        matches!(self, Self::LinearRgb | Self::Lab | Self::Custom)
    }
}

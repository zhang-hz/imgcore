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
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::LinearRgb => "linear_rgb",
            Self::Srgb => "srgb",
            Self::DisplayP3 => "display_p3",
            Self::ProPhotoRgb => "prophoto_rgb",
            Self::Rec2020 => "rec2020",
            Self::Rec709 => "rec709",
            Self::Lab => "lab",
            Self::Custom => "custom",
        }
    }

    pub fn is_linear(&self) -> bool {
        matches!(self, Self::LinearRgb | Self::Lab | Self::Custom)
    }

    /// 返回 lcms2 的色彩空间名称(`T_COLORSPACE` 字段对应字符串)。
    ///
    /// lcms2 的色彩空间签名使用空格填充的 4 字节格式（例如 `"RGB "`、`"Lab "`），
    /// 因此返回值均包含尾部空格以符合此约定。
    ///
    /// 当前映射只覆盖主流通用空间; Custom / Lab 由 ICC profile 自行决定。
    pub fn to_lcms2_name(&self) -> &'static str {
        match self {
            Self::LinearRgb => "RGB ",
            Self::Srgb => "RGB ",
            Self::DisplayP3 => "RGB ",
            Self::ProPhotoRgb => "RGB ",
            Self::Rec2020 => "RGB ",
            Self::Rec709 => "RGB ",
            Self::Lab => "Lab ",
            Self::Custom => "",
        }
    }
}

impl std::fmt::Display for ColorSpaceTag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for ColorSpaceTag {
    type Err = crate::errors::ImageError;
    fn from_str(s: &str) -> crate::errors::ImageResult<Self> {
        Ok(match s {
            "linear_rgb" => Self::LinearRgb,
            "srgb" => Self::Srgb,
            "display_p3" => Self::DisplayP3,
            "prophoto_rgb" => Self::ProPhotoRgb,
            "rec2020" => Self::Rec2020,
            "rec709" => Self::Rec709,
            "lab" => Self::Lab,
            "custom" => Self::Custom,
            other => {
                return Err(crate::errors::ImageError::ColorspaceError(
                    format!("unknown color space: {other}"),
                ))
            }
        })
    }
}

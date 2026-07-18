use serde::{Deserialize, Serialize};

/// 色彩空间标签枚举,标识图像使用的色彩空间标准。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorSpaceTag {
    /// 线性 RGB 色彩空间(无伽马校正)。
    LinearRgb,
    /// sRGB 色彩空间(标准 RGB,带伽马校正)。
    Srgb,
    /// Display P3 广色域色彩空间(Apple 标准)。
    DisplayP3,
    /// ProPhoto RGB 宽色域色彩空间(ROMM RGB)。
    ProPhotoRgb,
    /// ITU-R BT.2020 超高清电视/广色域色彩空间。
    Rec2020,
    /// ITU-R BT.709 高清电视色彩空间。
    Rec709,
    /// CIE L*a*b* 感知均匀色彩空间。
    Lab,
    /// 自定义/未知色彩空间,由 ICC profile 定义。
    Custom,
}

impl ColorSpaceTag {
    /// 返回色彩空间的字符串标识(蛇形命名,如 `"linear_rgb"`)。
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

    /// 判断该色彩空间是否为线性空间(无伽马校正)。
    ///
    /// 返回 `true` 的色彩空间包括: `LinearRgb`、`Lab` 和 `Custom`。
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

/// 通过 `as_str()` 格式化色彩空间标签。
impl std::fmt::Display for ColorSpaceTag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 从字符串解析色彩空间标签(与 `as_str()` 的输出对应)。
///
/// # Errors
/// 如果字符串不匹配任何已知色彩空间,返回 `ImageError::ColorspaceError`。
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

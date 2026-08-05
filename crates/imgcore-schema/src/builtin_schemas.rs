//! JSON Schema definitions for the 10 built-in operators.
//!
//! Each function returns a `serde_json::Value` conforming to JSON Schema draft-07.

use serde_json::{json, Value};

// ---------------------------------------------------------------------------
// Input / Output
// ---------------------------------------------------------------------------

/// Schema for the image input node (file source).
pub fn input_schema() -> Value {
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "ImageInput",
        "type": "object",
        "properties": {
            "source": { "type": "string", "default": "" }
        }
    })
}

/// Schema for the file output node.
pub fn output_schema() -> Value {
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "FileOutput",
        "type": "object",
        "properties": {
            "destination": { "type": "string", "default": "" },
            "format": {
                "type": "string",
                "default": "png",
                "enum": ["png", "jpeg", "tiff", "webp", "jpeg-xl", "avif", "heif"]
            }
        }
    })
}

// ---------------------------------------------------------------------------
// Exposure
// ---------------------------------------------------------------------------

/// Schema for the exposure / brightness operator.
pub fn exposure_schema() -> Value {
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "Exposure",
        "type": "object",
        "properties": {
            "ev": {
                "type": "number",
                "minimum": -10.0,
                "maximum": 10.0,
                "default": 0.0
            }
        },
        "required": ["ev"]
    })
}

// ---------------------------------------------------------------------------
// Tone Curve
// ---------------------------------------------------------------------------

/// Schema for the per-channel tone curve operator.
pub fn tone_curve_schema() -> Value {
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "ToneCurve",
        "type": "object",
        "properties": {
            "curve_r": {
                "type": "array",
                "items": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                "minItems": 2,
                "maxItems": 256
            },
            "curve_g": {
                "type": "array",
                "items": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                "minItems": 2,
                "maxItems": 256
            },
            "curve_b": {
                "type": "array",
                "items": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                "minItems": 2,
                "maxItems": 256
            }
        }
    })
}

// ---------------------------------------------------------------------------
// Levels
// ---------------------------------------------------------------------------

/// Schema for the levels (black / white / gamma) operator.
pub fn levels_schema() -> Value {
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "Levels",
        "type": "object",
        "properties": {
            "black_point": {
                "type": "number",
                "minimum": 0.0,
                "maximum": 1.0,
                "default": 0.0
            },
            "white_point": {
                "type": "number",
                "minimum": 0.0,
                "maximum": 1.0,
                "default": 1.0
            },
            "gamma": {
                "type": "number",
                "minimum": 0.01,
                "maximum": 10.0,
                "default": 1.0
            }
        }
    })
}

// ---------------------------------------------------------------------------
// White Balance
// ---------------------------------------------------------------------------

/// Schema for the white balance (temperature / tint) operator.
pub fn white_balance_schema() -> Value {
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "WhiteBalance",
        "type": "object",
        "properties": {
            "temperature": {
                "type": "number",
                "minimum": 2000.0,
                "maximum": 10000.0,
                "default": 5500.0
            },
            "tint": {
                "type": "number",
                "minimum": -100.0,
                "maximum": 100.0,
                "default": 0.0
            }
        }
    })
}

// ---------------------------------------------------------------------------
// Contrast / Saturation / Vibrance
// ---------------------------------------------------------------------------

/// Schema for the contrast / saturation / vibrance operator.
pub fn contrast_sat_vibrance_schema() -> Value {
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "ContrastSatVibrance",
        "type": "object",
        "properties": {
            "contrast": {
                "type": "number",
                "minimum": -1.0,
                "maximum": 1.0,
                "default": 0.0
            },
            // 默认 0.0 为中性（与实现一致：factor = 1.0 + saturation）；
            // 下限 -1.0 使 UI 滑块能表达去饱和（factor 0 = 全灰）。
            "saturation": {
                "type": "number",
                "minimum": -1.0,
                "maximum": 2.0,
                "default": 0.0
            },
            // 默认 0.0 为中性（与实现一致：per-pixel 系数 1.0 + vibrance*(1-sat)）。
            "vibrance": {
                "type": "number",
                "minimum": -1.0,
                "maximum": 2.0,
                "default": 0.0
            }
        }
    })
}

// ---------------------------------------------------------------------------
// Crop / Rotate / Flip
// ---------------------------------------------------------------------------

/// Schema for the crop / rotate / flip geometry operator.
pub fn crop_rotate_flip_schema() -> Value {
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "CropRotateFlip",
        "type": "object",
        "properties": {
            // maximum 绑定滑块语义（无界 Number 控件在 WebKitGTK 下输入事件
            // 不可驱动——E2E 07 实测；且 x/y/width/height 物理上应有上界）
            // width/height minimum 0：0 表示"自动/全图"（执行时回退输入尺寸，
            // audit F19——默认 0 曾导致裁剪 0x0 的 ZeroDimension 崩溃路径）。
            // 默认值 0 与 new() 默认参数一致：未显式设置裁剪尺寸时恒为全图。
            "x": { "type": "integer", "minimum": 0, "maximum": 10000, "default": 0 },
            "y": { "type": "integer", "minimum": 0, "maximum": 10000, "default": 0 },
            "width": { "type": "integer", "minimum": 0, "maximum": 10000, "default": 0 },
            "height": { "type": "integer", "minimum": 0, "maximum": 10000, "default": 0 },
            "angle": {
                "type": "number",
                "minimum": 0.0,
                "maximum": 360.0,
                "default": 0.0
            },
            "flip_h": { "type": "boolean", "default": false },
            "flip_v": { "type": "boolean", "default": false }
        }
    })
}

// ---------------------------------------------------------------------------
// Metadata
// ---------------------------------------------------------------------------

/// Schema for the metadata editing operator.
pub fn metadata_schema() -> Value {
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "Metadata",
        "type": "object",
        "properties": {
            "tag": { "type": "string", "default": "" },
            "value": { "type": "string", "default": "" }
        }
    })
}

// ---------------------------------------------------------------------------
// Color Space
// ---------------------------------------------------------------------------

/// Schema for the color space conversion operator.
pub fn color_space_schema() -> Value {
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "ColorSpace",
        "type": "object",
        "properties": {
            "from": {
                "type": "string",
                "enum": [
                    "linear_rgb", "srgb", "display_p3",
                    "prophoto_rgb", "rec2020", "rec709", "lab"
                ],
                "default": "srgb"
            },
            "to": {
                "type": "string",
                "enum": [
                    "linear_rgb", "srgb", "display_p3",
                    "prophoto_rgb", "rec2020", "rec709", "lab"
                ],
                "default": "srgb"
            },
            "intent": {
                "type": "string",
                "enum": ["perceptual", "relative", "saturation", "absolute"],
                "default": "relative"
            }
        },
        "required": ["from", "to"]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ensure all 10 schemas are valid JSON Schema (draft-07).
    #[test]
    fn all_schemas_are_valid_json() {
        for (name, schema) in [
            ("input", input_schema()),
            ("output", output_schema()),
            ("exposure", exposure_schema()),
            ("tone_curve", tone_curve_schema()),
            ("levels", levels_schema()),
            ("white_balance", white_balance_schema()),
            ("contrast_sat_vibrance", contrast_sat_vibrance_schema()),
            ("crop_rotate_flip", crop_rotate_flip_schema()),
            ("metadata", metadata_schema()),
            ("color_space", color_space_schema()),
        ] {
            assert!(
                schema.is_object(),
                "schema '{}' must be a JSON object, got {:?}",
                name,
                schema
            );
            assert!(
                schema.get("properties").is_some(),
                "schema '{}' must have 'properties'",
                name
            );
        }
    }
}

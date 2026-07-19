#![allow(clippy::all)]
pub fn jxl_encoder_schema() -> serde_json::Value {
    serde_json::json!({
        "title": "JPEG-XL Encoder",
        "type": "object",
        "properties": {
            "effort": {"type": "integer", "minimum": 1, "maximum": 9, "default": 7},
            "distance": {"type": "number", "minimum": 0.1, "maximum": 15.0, "default": 1.0},
            "quality": {"type": "integer", "minimum": 0, "maximum": 100, "default": 90},
            "alpha_quality": {"type": "integer", "minimum": 0, "maximum": 100, "default": 90}
        }
    })
}

/// 标准格式的编码参数 JSON Schema。
pub fn standard_encoder_schema() -> serde_json::Value {
    serde_json::json!({
        "title": "Standard Encoder",
        "type": "object",
        "properties": {
            "quality": {"type": "integer", "minimum": 1, "maximum": 100, "default": 92},
            "compression": {"type": "string", "enum": ["none", "lzw", "deflate"], "default": "lzw"},
            "progressive": {"type": "boolean", "default": false}
        }
    })
}

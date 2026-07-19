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

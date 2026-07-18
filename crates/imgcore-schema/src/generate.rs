use crate::types::SchemaError;
use schemars::JsonSchema;
use serde_json::Value;

/// 通过 `schemars` 从 Rust 类型生成 JSON Schema。
///
/// # Errors
///
/// 如果序列化生成的 Schema 失败，返回 `SchemaError::Compile`。
pub fn generate<T: JsonSchema>() -> Result<Value, SchemaError> {
    let root_schema = schemars::schema_for!(T);
    serde_json::to_value(&root_schema)
        .map_err(|e| SchemaError::Compile(format!("schema generation failed: {e}")))
}

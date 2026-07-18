use crate::types::SchemaError;
use schemars::JsonSchema;
use serde_json::Value;

/// Generate a JSON Schema from a Rust type via `schemars`.
pub fn generate<T: JsonSchema>() -> Result<Value, SchemaError> {
    let root_schema = schemars::schema_for!(T);
    serde_json::to_value(&root_schema)
        .map_err(|e| SchemaError::Compile(format!("schema generation failed: {e}")))
}

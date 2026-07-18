use schemars::JsonSchema;
use serde_json::Value;

/// Generate a JSON Schema from a Rust type via `schemars`.
pub fn generate<T: JsonSchema>() -> Value {
    let root_schema = schemars::schema_for!(T);
    serde_json::to_value(&root_schema).unwrap_or(serde_json::Value::Null)
}

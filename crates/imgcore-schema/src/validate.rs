use crate::types::SchemaError;
use jsonschema::JSONSchema;
use serde_json::Value;

/// 用 schema 中声明的 `default` 填充 `params` 缺失字段（就地修改）。
///
/// 用于 `set_params` 校验前的归一化：前端新增节点时 `params` 为空对象
/// （`{}`），缺省字段由 schema 默认值补齐后校验才可通过（例如
/// `exposure` 的 `required: ["ev"]`）；同时保证算子执行时能读到完整参数。
pub fn fill_defaults(schema: &Value, params: &mut Value) {
    let Some(props) = schema.get("properties").and_then(|p| p.as_object()) else {
        return;
    };
    let Some(obj) = params.as_object_mut() else {
        return;
    };
    for (key, prop) in props {
        if !obj.contains_key(key) {
            if let Some(default) = prop.get("default") {
                obj.insert(key.clone(), default.clone());
            }
        }
    }
}

/// Validate a JSON value against a JSON Schema (draft-07).
///
/// # Errors
///
/// Returns `SchemaError::Compile` if the schema itself is invalid,
/// or `SchemaError::Validate` if the value fails validation.
pub fn validate(schema: &Value, value: &Value) -> Result<(), SchemaError> {
    let compiled = JSONSchema::options()
        .with_draft(jsonschema::Draft::Draft7)
        .compile(schema)
        .map_err(|e| SchemaError::Compile(e.to_string()))?;

    // The iterator returned by validate borrows compiled, so we consume
    // it eagerly to avoid lifetime issues.
    let errors: Vec<String> = match compiled.validate(value) {
        Ok(()) => return Ok(()),
        Err(iter) => iter.map(|e| e.to_string()).collect(),
    };
    Err(SchemaError::Validate(errors.join("; ")))
}

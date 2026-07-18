use crate::types::SchemaError;
use jsonschema::JSONSchema;
use serde_json::Value;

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

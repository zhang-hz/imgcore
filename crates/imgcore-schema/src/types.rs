use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum SchemaError {
    #[error("compile: {0}")]
    Compile(String),

    #[error("validate: {0}")]
    Validate(String),

    #[error("missing field: {0}")]
    Missing(String),
}

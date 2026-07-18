use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Schema 操作过程中可能发生的错误。
#[derive(Debug, Error, PartialEq, Serialize, Deserialize)]
pub enum SchemaError {
    /// Schema 编译失败（JSON Schema 本身无效）。
    #[error("compile: {0}")]
    Compile(String),

    /// 值校验失败（值不符合 Schema 约束）。
    #[error("validate: {0}")]
    Validate(String),

    /// 缺少必要字段。
    #[error("missing field: {0}")]
    Missing(String),
}

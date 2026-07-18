use serde::{Deserialize, Serialize};
use thiserror::Error;

/// 算子执行过程中的错误类型。
#[derive(Debug, Error, PartialEq, Clone, Serialize, Deserialize)]
pub enum OpError {
    /// 输入数据无效（例如图像格式不支持、输入缺失）。
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// 参数校验失败（例如参数值超出范围、类型不匹配）。
    #[error("invalid parameter: {0}")]
    InvalidParam(String),

    /// I/O 操作失败（例如文件读写错误）。
    #[error("I/O error: {0}")]
    IoError(String),

    /// 算子内部错误（例如线程池创建失败、状态不一致）。
    #[error("internal error: {0}")]
    InternalError(String),

    /// 插件返回的错误码。
    #[error("plugin error code: {0}")]
    PluginError(i32),

    /// 算子未实现 `process` 方法。
    #[error("process not implemented")]
    NotImplemented,
}

/// JSON Schema 校验相关的错误类型。
#[derive(Debug, Error, PartialEq, Clone, Serialize, Deserialize)]
pub enum SchemaError {
    /// 输入的 JSON 字符串不合法。
    #[error("invalid JSON: {0}")]
    InvalidJson(String),

    /// 字段类型与 Schema 定义不匹配。
    #[error("type mismatch: expected {expected}, got {actual}")]
    TypeMismatch {
        /// 期望的类型描述。
        expected: String,
        /// 实际得到的类型描述。
        actual: String,
    },

    /// 值未通过 Schema 定义的自定义校验规则。
    #[error("validation error: {0}")]
    ValidationError(String),

    /// 必填字段缺失。
    #[error("required field missing: {0}")]
    MissingField(String),
}

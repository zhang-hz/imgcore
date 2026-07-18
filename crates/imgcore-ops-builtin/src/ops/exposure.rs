//! Exposure 算子:曝光度调节(骨架)。

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

/// Exposure 曝光度算子。
#[derive(Serialize, Deserialize)]
pub struct Exposure {
    id: String,
    params: Value,
}

impl Exposure {
    /// 创建 Exposure 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({"ev": 0.0}),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::exposure_schema)
    }
}

impl ImageOp for Exposure {
    fn id(&self) -> &str { &self.id }
    fn schema(&self) -> &Value { Self::schema_static() }
    fn params(&self) -> &Value { &self.params }
    fn set_params(&mut self, params: Value) -> Result<(), imgcore_ops_sdk::SchemaError> {
        self.params = params;
        Ok(())
    }
    fn as_any(&self) -> &dyn Any { self }
    fn process(&self, _ctx: &mut OpContext, _inputs: &[SharedImage]) -> Result<Vec<SharedImage>, OpError> {
        Err(OpError::NotImplemented)
    }
}

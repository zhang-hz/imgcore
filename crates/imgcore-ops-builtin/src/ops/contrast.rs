//! Contrast 算子:对比度 / 饱和度 / 鲜艳度(骨架)。

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

/// Contrast 对比度/饱和度/鲜艳度算子。
#[derive(Serialize, Deserialize)]
pub struct Contrast {
    id: String,
    params: Value,
}

impl Contrast {
    /// 创建 Contrast 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "contrast": 0.0,
                "saturation": 1.0,
                "vibrance": 1.0
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::contrast_sat_vibrance_schema)
    }
}

impl ImageOp for Contrast {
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

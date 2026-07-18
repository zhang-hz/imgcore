//! ToneCurve 算子:色调曲线(骨架)。

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

/// ToneCurve 色调曲线算子。
#[derive(Serialize, Deserialize)]
pub struct ToneCurve {
    id: String,
    params: Value,
}

impl ToneCurve {
    /// 创建 ToneCurve 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "curve_r": [0.0, 1.0],
                "curve_g": [0.0, 1.0],
                "curve_b": [0.0, 1.0]
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::tone_curve_schema)
    }
}

impl ImageOp for ToneCurve {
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

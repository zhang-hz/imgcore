//! CropRotateFlip 算子:裁剪 / 旋转 / 翻转(骨架)。

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

/// CropRotateFlip 裁剪/旋转/翻转几何算子。
#[derive(Serialize, Deserialize)]
pub struct CropRotateFlip {
    id: String,
    params: Value,
}

impl CropRotateFlip {
    /// 创建 CropRotateFlip 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "x": 0,
                "y": 0,
                "width": 1920,
                "height": 1080,
                "angle": 0.0,
                "flip_h": false,
                "flip_v": false
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::crop_rotate_flip_schema)
    }
}

impl ImageOp for CropRotateFlip {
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

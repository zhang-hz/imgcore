use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, SchemaError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

#[derive(Serialize, Deserialize, Clone)]
pub struct TransformOp {
    id: String,
    params: Value,
}

impl TransformOp {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({"rotate": 0.0, "flip_h": false, "flip_v": false}),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(|| {
            serde_json::json!({
                "id": "builtin:transform",
                "display_name": "Transform",
                "description": "Rotate, flip, and resize images",
                "category": "Transform",
                "parameters": [
                    {"key": "rotate", "label": "Rotation Angle", "widget": "Slider", "default": 0.0, "min": -180.0, "max": 180.0, "step": 0.1, "unit": "°", "group": "Basic"},
                    {"key": "flip_h", "label": "Flip Horizontal", "widget": "Bool", "default": false, "group": "Basic"},
                    {"key": "flip_v", "label": "Flip Vertical", "widget": "Bool", "default": false, "group": "Basic"}
                ]
            })
        })
    }
}

impl ImageOp for TransformOp {
    fn id(&self) -> &str {
        &self.id
    }
    fn schema(&self) -> &Value {
        Self::schema_static()
    }
    fn params(&self) -> &Value {
        &self.params
    }
    fn set_params(&mut self, params: Value) -> Result<(), SchemaError> {
        self.params = params;
        Ok(())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn clone_box(&self) -> Box<dyn ImageOp> {
        Box::new(self.clone())
    }
    fn process(
        &self,
        _ctx: &mut OpContext,
        _inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        Err(OpError::NotImplemented)
    }
}

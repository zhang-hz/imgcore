use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, SchemaError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

#[derive(Serialize, Deserialize, Clone)]
pub struct Lut3DOp {
    id: String,
    params: Value,
}

impl Lut3DOp {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({"source_lut": "", "intensity": 1.0}),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(|| {
            serde_json::json!({
                "id": "builtin:lut3d",
                "display_name": "3D LUT",
                "description": "Apply a 3D LUT (cube file) for color grading",
                "category": "Color",
                "parameters": [
                    {"key": "source_lut", "label": "LUT File", "widget": "Path", "default": "", "group": "Basic"},
                    {"key": "intensity", "label": "Intensity", "widget": "Slider", "default": 1.0, "min": 0.0, "max": 1.0, "step": 0.01, "group": "Basic"}
                ]
            })
        })
    }
}

impl ImageOp for Lut3DOp {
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

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, SchemaError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

#[derive(Serialize, Deserialize, Clone)]
pub struct LensCorrectOp {
    id: String,
    params: Value,
}

impl LensCorrectOp {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({"make": "", "model": "", "focal": 0.0, "distortion": 0.0, "ca": 0.0}),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(|| {
            serde_json::json!({
                "id": "builtin:lens_correct",
                "display_name": "Lens Correction",
                "description": "Correct lens distortion, chromatic aberration, and vignetting",
                "category": "Correction",
                "parameters": [
                    {"key": "make", "label": "Lens Make", "widget": "Text", "default": "", "group": "Profile"},
                    {"key": "model", "label": "Lens Model", "widget": "Text", "default": "", "group": "Profile"},
                    {"key": "focal", "label": "Focal Length", "widget": "Number", "default": 0.0, "min": 0.0, "group": "Profile"},
                    {"key": "distortion", "label": "Distortion", "widget": "Slider", "default": 0.0, "min": -100.0, "max": 100.0, "step": 1.0, "group": "Manual"},
                    {"key": "ca", "label": "Chromatic Aberration", "widget": "Slider", "default": 0.0, "min": -100.0, "max": 100.0, "step": 1.0, "group": "Manual"}
                ]
            })
        })
    }
}

impl ImageOp for LensCorrectOp {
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

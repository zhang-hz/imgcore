use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, SchemaError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

#[derive(Serialize, Deserialize, Clone)]
pub struct AiDenoiseOp {
    id: String,
    params: Value,
}

impl AiDenoiseOp {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({"strength": 0.5, "preserve_detail": true}),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(|| {
            serde_json::json!({
                "id": "builtin:ai_denoise",
                "display_name": "AI Denoise",
                "description": "AI-powered noise reduction",
                "category": "Enhance",
                "parameters": [
                    {"key": "strength", "label": "Strength", "widget": "Slider", "default": 0.5, "min": 0.0, "max": 1.0, "step": 0.01, "group": "Basic"},
                    {"key": "preserve_detail", "label": "Preserve Detail", "widget": "Bool", "default": true, "group": "Basic"}
                ]
            })
        })
    }
}

impl ImageOp for AiDenoiseOp {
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

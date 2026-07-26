use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, SchemaError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

#[derive(Serialize, Deserialize, Clone)]
pub struct TimeShiftOp {
    id: String,
    params: Value,
}

impl TimeShiftOp {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({"shift_hours": 0, "shift_days": 0}),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(|| {
            serde_json::json!({
                "id": "builtin:time_shift",
                "display_name": "Time Shift",
                "description": "Adjust image capture timestamp",
                "category": "Metadata",
                "parameters": [
                    {"key": "shift_hours", "label": "Shift Hours", "widget": "Number", "default": 0, "group": "Basic"},
                    {"key": "shift_days", "label": "Shift Days", "widget": "Number", "default": 0, "group": "Basic"}
                ]
            })
        })
    }
}

impl ImageOp for TimeShiftOp {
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

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, SchemaError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

#[derive(Serialize, Deserialize, Clone)]
pub struct GpsSetOp {
    id: String,
    params: Value,
}

impl GpsSetOp {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({"latitude": 0.0, "longitude": 0.0, "altitude": 0.0}),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(|| {
            serde_json::json!({
                "id": "builtin:gps_set",
                "display_name": "GPS Location",
                "description": "Set GPS coordinates and altitude",
                "category": "Metadata",
                "parameters": [
                    {"key": "latitude", "label": "Latitude", "widget": "Number", "default": 0.0, "min": -90.0, "max": 90.0, "group": "Basic"},
                    {"key": "longitude", "label": "Longitude", "widget": "Number", "default": 0.0, "min": -180.0, "max": 180.0, "group": "Basic"},
                    {"key": "altitude", "label": "Altitude", "widget": "Number", "default": 0.0, "group": "Basic"}
                ]
            })
        })
    }
}

impl ImageOp for GpsSetOp {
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

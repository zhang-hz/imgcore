use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, SchemaError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

#[derive(Serialize, Deserialize, Clone)]
pub struct ExifRwOp {
    id: String,
    params: Value,
}

impl ExifRwOp {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({"tags": "", "rating": 0, "copyright": "", "description": ""}),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(|| {
            serde_json::json!({
                "id": "builtin:exif_rw",
                "display_name": "EXIF Metadata",
                "description": "Read and write EXIF / IPTC / XMP metadata",
                "category": "Metadata",
                "parameters": [
                    {"key": "tags", "label": "Keywords", "widget": "Text", "default": "", "group": "Basic"},
                    {"key": "rating", "label": "Rating", "widget": "Enum", "default": 0, "enum_values": [0, 1, 2, 3, 4, 5], "enum_labels": ["None", "1 Star", "2 Stars", "3 Stars", "4 Stars", "5 Stars"], "group": "Basic"},
                    {"key": "copyright", "label": "Copyright", "widget": "Text", "default": "", "group": "Basic"},
                    {"key": "description", "label": "Description", "widget": "Text", "default": "", "group": "Basic"}
                ]
            })
        })
    }
}

impl ImageOp for ExifRwOp {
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

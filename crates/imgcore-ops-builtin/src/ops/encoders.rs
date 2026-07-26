use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, SchemaError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

macro_rules! make_encoder {
    ($name:ident, $id:expr, $display_name:expr, $desc:expr, $schema_fn:expr) => {
        #[derive(Serialize, Deserialize, Clone)]
        pub struct $name {
            id: String,
            params: Value,
        }

        impl $name {
            pub fn new(id: impl Into<String>) -> Self {
                Self {
                    id: id.into(),
                    params: serde_json::json!({"quality": 90}),
                }
            }

            fn schema_static() -> &'static Value {
                static SCHEMA: OnceLock<Value> = OnceLock::new();
                SCHEMA.get_or_init(|| serde_json::json!($schema_fn()))
            }
        }

        impl ImageOp for $name {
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
    };
}

fn encoder_base_schema(quality_label: &str, quality_default: i64) -> serde_json::Value {
    serde_json::json!({
        "parameters": [
            {"key": "quality", "label": quality_label, "widget": "Slider", "default": quality_default, "min": 0, "max": 100, "step": 1, "group": "Basic"},
            {"key": "lossless", "label": "Lossless", "widget": "Bool", "default": false, "group": "Advanced"}
        ]
    })
}

make_encoder!(HeifEncoder, "builtin:heif_encoder", "HEIF Export", "Export to HEIF format", || encoder_base_schema("Quality", 90));
make_encoder!(JxlEncoder, "builtin:jxl_encoder", "JXL Export", "Export to JPEG XL format", || encoder_base_schema("Distance", 1));
make_encoder!(AvifEncoder, "builtin:avif_encoder", "AVIF Export", "Export to AVIF format", || encoder_base_schema("Quality", 90));
make_encoder!(TiffEncoder, "builtin:tiff_encoder", "TIFF Export", "Export to TIFF format", || serde_json::json!({
    "parameters": [
        {"key": "compression", "label": "Compression", "widget": "Enum", "default": "lzw", "enum_values": ["none", "lzw", "deflate"], "enum_labels": ["None", "LZW", "Deflate"], "group": "Basic"},
        {"key": "bit_depth", "label": "Bit Depth", "widget": "Enum", "default": 8, "enum_values": [8, 16], "enum_labels": ["8-bit", "16-bit"], "group": "Basic"}
    ]
}));
make_encoder!(PngEncoder, "builtin:png_encoder", "PNG Export", "Export to PNG format", || serde_json::json!({
    "parameters": [
        {"key": "compression_level", "label": "Compression", "widget": "Slider", "default": 6, "min": 0, "max": 9, "step": 1, "group": "Basic"}
    ]
}));

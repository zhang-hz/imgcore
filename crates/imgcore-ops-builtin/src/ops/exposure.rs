//! Exposure 算子: 曝光度调节。

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::Arc;
use std::sync::OnceLock;

/// Exposure 曝光度算子。
#[derive(Serialize, Deserialize)]
pub struct Exposure {
    id: String,
    params: Value,
}

impl Exposure {
    /// 创建 Exposure 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({"ev": 0.0}),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::exposure_schema)
    }
}

impl ImageOp for Exposure {
    fn id(&self) -> &str {
        &self.id
    }
    fn schema(&self) -> &Value {
        Self::schema_static()
    }
    fn params(&self) -> &Value {
        &self.params
    }
    fn set_params(&mut self, params: Value) -> Result<(), imgcore_ops_sdk::SchemaError> {
        self.params = params;
        Ok(())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }

    /// 处理图像：应用曝光度调节（EV 倍增）。
    ///
    /// 像素值乘以 `2^EV`，结果截断至 `[0.0, 1.0]` 范围。
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;
        let mut output = (**img).clone();

        let ev = self.params["ev"].as_f64().unwrap_or(0.0) as f32;
        let factor = 2f32.powf(ev);
        let w = output.width();
        let h = output.height();
        let stride = output.stride_pixels() as usize;
        let ch = output.channels() as usize;
        let rgb = ch.min(3);
        let pixels = output.as_slice_mut();

        for y in 0..h {
            for x in 0..w {
                let start = y as usize * stride + x as usize * ch;
                for c in 0..rgb {
                    pixels[start + c] = (pixels[start + c] * factor).clamp(0.0, 1.0);
                }
            }
        }

        Ok(vec![Arc::new(output)])
    }
}

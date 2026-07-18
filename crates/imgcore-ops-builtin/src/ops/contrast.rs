//! Contrast 算子: 对比度 / 饱和度。

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::Arc;
use std::sync::OnceLock;

/// Contrast 对比度/饱和度算子。
#[derive(Serialize, Deserialize)]
pub struct Contrast {
    id: String,
    params: Value,
}

impl Contrast {
    /// 创建 Contrast 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "contrast": 0.0,
                "saturation": 0.0,
                "vibrance": 0.0
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::contrast_sat_vibrance_schema)
    }
}

impl ImageOp for Contrast {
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

    /// 处理图像：应用对比度与饱和度调节。
    ///
    /// 对比度基于中点缩放实现；饱和度采用亮度加权混合（仅作用于 RGB 通道）。
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;
        let mut output = (**img).clone();

        let contrast = self.params["contrast"].as_f64().unwrap_or(0.0) as f32;
        let saturation = self.params["saturation"].as_f64().unwrap_or(0.0) as f32;

        let w = output.width();
        let h = output.height();
        let stride = output.stride_pixels() as usize;
        let ch = output.channels() as usize;
        let rgb = ch.min(3);
        let pixels = output.as_slice_mut();

        // Apply contrast first, then saturation (only for RGB channels).
        for y in 0..h {
            for x in 0..w {
                let start = y as usize * stride + x as usize * ch;

                // --- Contrast: midpoint-based scaling ---
                for c in 0..rgb {
                    let p = pixels[start + c];
                    pixels[start + c] = ((p - 0.5) * (1.0 + contrast) + 0.5).clamp(0.0, 1.0);
                }

                // --- Saturation: luminance-based blending ---
                if rgb == 3 {
                    let r = pixels[start];
                    let g = pixels[start + 1];
                    let b = pixels[start + 2];
                    let luma = 0.299 * r + 0.587 * g + 0.114 * b;
                    pixels[start] = luma + (r - luma) * (1.0 + saturation);
                    pixels[start + 1] = luma + (g - luma) * (1.0 + saturation);
                    pixels[start + 2] = luma + (b - luma) * (1.0 + saturation);
                }
            }
        }

        Ok(vec![Arc::new(output)])
    }
}

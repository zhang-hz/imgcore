//! Levels 算子: 黑/白场 + Gamma 调节。

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::Arc;
use std::sync::OnceLock;

/// Levels 黑/白场 + Gamma 算子。
#[derive(Serialize, Deserialize)]
pub struct Levels {
    id: String,
    params: Value,
}

impl Levels {
    /// 创建 Levels 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "black_point": 0.0,
                "white_point": 1.0,
                "gamma": 1.0
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::levels_schema)
    }
}

impl ImageOp for Levels {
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

    /// 处理图像：应用黑场/白场映射与 Gamma 校正。
    ///
    /// `v' = ((v - black) / (white - black))^{gamma}`，结果截断至 `[0.0, 1.0]`。
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;
        let mut output = (**img).clone();

        let black = self.params["black_point"].as_f64().unwrap_or(0.0) as f32;
        let white = self.params["white_point"].as_f64().unwrap_or(1.0) as f32;
        let gamma = self.params["gamma"].as_f64().unwrap_or(1.0) as f32;
        let gamma = gamma.max(f32::EPSILON);
        let range = if (white - black).abs() > f32::EPSILON {
            white - black
        } else {
            1.0
        };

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
                    let p = pixels[start + c];
                    let v = ((p - black) / range).clamp(0.0, 1.0).powf(gamma);
                    pixels[start + c] = v;
                }
            }
        }

        Ok(vec![Arc::new(output)])
    }
}

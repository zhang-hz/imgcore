//! ToneCurve 算子: 色调曲线 (1D LUT 线性插值)。

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::Arc;
use std::sync::OnceLock;

/// 对单通道值 v (0-1) 应用 1D LUT 线性插值。
fn apply_lut(v: f32, lut: &[f32]) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if lut.is_empty() {
        return v;
    }
    let last = (lut.len() - 1) as f32;
    let idx = v * last;
    let lo = idx.floor() as usize;
    let hi = (lo + 1).min(lut.len() - 1);
    let frac = idx - lo as f32;
    lut[lo] + (lut[hi] - lut[lo]) * frac
}

/// ToneCurve 色调曲线算子。
#[derive(Serialize, Deserialize)]
pub struct ToneCurve {
    id: String,
    params: Value,
}

impl ToneCurve {
    /// 创建 ToneCurve 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "curve_r": [0.0, 1.0],
                "curve_g": [0.0, 1.0],
                "curve_b": [0.0, 1.0]
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::tone_curve_schema)
    }
}

impl ImageOp for ToneCurve {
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

    /// 处理图像：对 R/G/B 通道分别应用 1D LUT 线性插值曲线。
    ///
    /// Alpha 通道保持不变。
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;
        let mut output = (**img).clone();

        let curve_r: Vec<f32> = self.params["curve_r"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_f64())
                    .map(|v| v as f32)
                    .collect()
            })
            .unwrap_or_else(|| vec![0.0, 1.0]);
        let curve_g: Vec<f32> = self.params["curve_g"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_f64())
                    .map(|v| v as f32)
                    .collect()
            })
            .unwrap_or_else(|| vec![0.0, 1.0]);
        let curve_b: Vec<f32> = self.params["curve_b"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_f64())
                    .map(|v| v as f32)
                    .collect()
            })
            .unwrap_or_else(|| vec![0.0, 1.0]);

        let w = output.width();
        let h = output.height();
        let stride = output.stride_pixels() as usize;
        let ch = output.channels() as usize;
        let pixels = output.as_slice_mut();

        for y in 0..h {
            for x in 0..w {
                let start = y as usize * stride + x as usize * ch;
                if ch >= 1 {
                    pixels[start] = apply_lut(pixels[start], &curve_r);
                }
                if ch >= 2 {
                    pixels[start + 1] = apply_lut(pixels[start + 1], &curve_g);
                }
                if ch >= 3 {
                    pixels[start + 2] = apply_lut(pixels[start + 2], &curve_b);
                }
                // Alpha (index 3 if ch >= 4) remains unchanged.
            }
        }

        Ok(vec![Arc::new(output)])
    }
}

//! WhiteBalance 算子: 色温 + 色调。

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::Arc;
use std::sync::OnceLock;

/// WhiteBalance 白平衡(色温+色调)算子。
#[derive(Serialize, Deserialize, Clone)]
pub struct WhiteBalance {
    id: String,
    params: Value,
}

impl WhiteBalance {
    /// 创建 WhiteBalance 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "temperature": 6500.0,
                "tint": 0.0
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::white_balance_schema)
    }
}

impl ImageOp for WhiteBalance {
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

    fn clone_box(&self) -> Box<dyn imgcore_ops_sdk::ImageOp> {
        Box::new(self.clone())
    }

    /// 处理图像：基于色温与色调参数调整白平衡。
    ///
    /// 当前实现使用简化的逐通道乘数近似，Alpha 通道保持不变。
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let start = std::time::Instant::now();
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;
        let mut output = (**img).clone();

        let temp = self.params["temperature"].as_f64().unwrap_or(6500.0) as f32;
        let _tint = self.params["tint"].as_f64().unwrap_or(0.0) as f32;

        // Simplified per-channel multipliers based on temperature.
        let r_mult = 1.0 + (temp - 6500.0) / 3500.0 * 0.1;
        let g_mult = 1.0;
        let b_mult = 1.0 - (temp - 6500.0) / 3500.0 * 0.1;

        let w = output.width();
        let h = output.height();
        let stride = output.stride_pixels() as usize;
        let ch = output.channels() as usize;
        let pixels = output.as_slice_mut();

        for y in 0..h {
            for x in 0..w {
                let start = y as usize * stride + x as usize * ch;
                if ch >= 1 {
                    pixels[start] *= r_mult;
                }
                if ch >= 2 {
                    pixels[start + 1] *= g_mult;
                }
                if ch >= 3 {
                    pixels[start + 2] *= b_mult;
                }
                // Alpha (index 3 if ch >= 4) remains unchanged.
            }
        }

        let duration_ms = start.elapsed().as_millis() as u64;
        tracing::info!(
            code = "op_process",
            op_id = %self.id(),
            duration_ms = duration_ms,
            "operator process",
        );
        Ok(vec![Arc::new(output)])
    }
}

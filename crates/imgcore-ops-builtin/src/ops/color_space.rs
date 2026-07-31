//! ColorSpace 算子: 色彩空间转换 (SP1 为 pass-through)。

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

/// ColorSpace 色彩空间转换算子。
#[derive(Serialize, Deserialize, Clone)]
pub struct ColorSpace {
    id: String,
    params: Value,
}

impl ColorSpace {
    /// 创建 ColorSpace 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "from": "srgb",
                "to": "srgb",
                "intent": "relative"
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::color_space_schema)
    }
}

impl ImageOp for ColorSpace {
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

    /// 处理图像：当前 SP1 阶段为 pass-through，直接返回输入图像。
    /// 真实转换（基于 lcms2）将在 SP2 中实现。
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let start = std::time::Instant::now();
        // SP1: pass-through — real conversion via lcms2 will be in SP2.
        let output = inputs
            .first()
            .map(|img| vec![SharedImage::clone(img)])
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;
        let duration_ms = start.elapsed().as_millis() as u64;
        tracing::info!(
            code = "op_process",
            op_id = %self.id(),
            duration_ms = duration_ms,
            "operator process",
        );
        Ok(output)
    }
}

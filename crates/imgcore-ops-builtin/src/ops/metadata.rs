//! MetadataNode 算子: 元数据编辑 (SP1 为 pass-through)。

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

/// MetadataNode 元数据编辑算子。
#[derive(Serialize, Deserialize, Clone)]
pub struct MetadataNode {
    id: String,
    params: Value,
}

impl MetadataNode {
    /// 创建 MetadataNode 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({"tag": "", "value": ""}),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::metadata_schema)
    }
}

impl ImageOp for MetadataNode {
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
    /// 真实元数据编辑将在 SP2 中实现。
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let start = std::time::Instant::now();
        // SP1: pass-through — metadata editing will be implemented in SP2.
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

use crate::{ImageOp, OpContext, OpError};
use imgcore_buffer::SharedImage;
use serde_json::Value;
use std::path::PathBuf;

pub trait InputOp: ImageOp {
    fn source_path(&self) -> Option<&PathBuf> { None }
}

/// 内存中已读图像的 input 节点(供 E2E 测试用)。
pub struct MemoryInput {
    id: String,
    image: SharedImage,
}
impl MemoryInput {
    pub fn new(id: impl Into<String>, image: SharedImage) -> Self {
        Self { id: id.into(), image }
    }
}
impl ImageOp for MemoryInput {
    fn id(&self) -> &str { &self.id }
    fn schema(&self) -> &Value { static_input_schema() }
    fn params(&self) -> &Value { static_input_params() }
    fn set_params(&mut self, _: Value) -> Result<(), crate::errors::SchemaError> { Ok(()) }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn process(&self, _: &mut OpContext, _: &[SharedImage]) -> Result<Vec<SharedImage>, OpError> {
        Ok(vec![SharedImage::clone(&self.image)])
    }
}
fn static_input_schema() -> &'static Value {
    Box::leak(Box::new(serde_json::json!({"type":"object","properties":{}})))
}
fn static_input_params() -> &'static Value {
    Box::leak(Box::new(serde_json::json!({})))
}

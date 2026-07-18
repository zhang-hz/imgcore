use crate::{ImageOp, OpContext, OpError};
use imgcore_buffer::SharedImage;
use serde_json::Value;

/// Output 节点:接收上游图像,触发写入逻辑(实际写盘由文件 I/O 模块)。
/// 本 trait 不强制 on-disk 写入;plugin 实现可在 process 内部写。
pub trait OutputOp: ImageOp {
    fn destination_path(&self) -> Option<&std::path::Path> { None }
    fn last_written_ok(&self) -> bool { true }
}

/// 内存 output 节点(供 E2E 测试):仅存储最近一次输出。
pub struct MemoryOutput {
    id: String,
    last: std::sync::Mutex<Option<SharedImage>>,
}
impl MemoryOutput {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), last: std::sync::Mutex::new(None) }
    }
    pub fn last(&self) -> Option<SharedImage> {
        self.last.lock().unwrap().clone()
    }
}
impl ImageOp for MemoryOutput {
    fn id(&self) -> &str { &self.id }
    fn schema(&self) -> &Value { Box::leak(Box::new(serde_json::json!({"type":"object","properties":{}}))) }
    fn params(&self) -> &Value { Box::leak(Box::new(serde_json::json!({}))) }
    fn set_params(&mut self, _: Value) -> Result<(), crate::errors::SchemaError> { Ok(()) }
    fn process(&self, _: &mut OpContext, inputs: &[SharedImage]) -> Result<Vec<SharedImage>, OpError> {
        let img = inputs.first().ok_or_else(|| OpError::InvalidInput("output 需要上游 input".into()))?.clone();
        *self.last.lock().unwrap() = Some(SharedImage::clone(&img));
        Ok(vec![img])
    }
}

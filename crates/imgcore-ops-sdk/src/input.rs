use crate::{ImageOp, OpContext, OpError};
use imgcore_buffer::SharedImage;
use serde_json::Value;
use std::path::PathBuf;

/// 输入算子 trait，表示可作为图像输入源。
///
/// 实现此 trait 的算子可以从文件系统、内存或其他来源提供图像数据。
pub trait InputOp: ImageOp {
    /// 返回输入源的文件路径（如适用），默认为 `None`。
    fn source_path(&self) -> Option<&PathBuf> {
        None
    }
}

/// 内存中已读取图像的输入节点，供 E2E 测试使用。
///
/// 直接持有一张 [`SharedImage`]，`process` 时将其原样返回。
#[derive(Clone)]
pub struct MemoryInput {
    id: String,
    image: SharedImage,
}
impl MemoryInput {
    /// 创建新的内存输入节点。
    ///
    /// # 参数
    /// * `id` — 算子唯一标识符。
    /// * `image` — 内存中已加载的图像。
    pub fn new(id: impl Into<String>, image: SharedImage) -> Self {
        Self {
            id: id.into(),
            image,
        }
    }
}
impl ImageOp for MemoryInput {
    fn id(&self) -> &str {
        &self.id
    }
    fn schema(&self) -> &Value {
        static_input_schema()
    }
    fn params(&self) -> &Value {
        static_input_params()
    }
    fn set_params(&mut self, _: Value) -> Result<(), crate::errors::SchemaError> {
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn process(&self, _: &mut OpContext, _: &[SharedImage]) -> Result<Vec<SharedImage>, OpError> {
        Ok(vec![SharedImage::clone(&self.image)])
    }
    fn clone_box(&self) -> Box<dyn ImageOp> {
        Box::new(self.clone())
    }
}
fn static_input_schema() -> &'static Value {
    Box::leak(Box::new(
        serde_json::json!({"type":"object","properties":{}}),
    ))
}
fn static_input_params() -> &'static Value {
    Box::leak(Box::new(serde_json::json!({})))
}

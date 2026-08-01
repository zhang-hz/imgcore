use crate::{ImageOp, OpContext, OpError};
use imgcore_buffer::SharedImage;
use serde_json::Value;

/// 输出算子 trait，表示可接收上游图像并触发写入逻辑。
///
/// 实际的磁盘写入由文件 I/O 模块负责；本 trait 不强制 on-disk 写入，
/// 插件可以在 `process` 内部自行处理持久化。
pub trait OutputOp: ImageOp {
    /// 返回输出目标路径（如适用），默认为 `None`。
    fn destination_path(&self) -> Option<&std::path::Path> {
        None
    }
    /// 上次写入是否成功，默认为 `true`。
    fn last_written_ok(&self) -> bool {
        true
    }
}

/// 内存输出节点，供 E2E 测试使用。
///
/// 仅存储最近一次处理后的输出图像，不执行实际的文件写入。
/// 内部状态用 `Arc<Mutex<...>>` 共享：`clone_box` 出来的副本与原始节点
/// 写入同一槽位，图执行后可从外部 handle 读取结果。
pub struct MemoryOutput {
    id: String,
    last: std::sync::Arc<std::sync::Mutex<Option<SharedImage>>>,
}

/// 手动实现 [`Clone`]：共享内部 `Arc`（clone_box 副本与原始节点指向同一状态，
/// 执行后任一 handle 都能读到结果）。
impl Clone for MemoryOutput {
    fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            last: std::sync::Arc::clone(&self.last),
        }
    }
}
impl MemoryOutput {
    /// 创建新的内存输出节点。
    ///
    /// # 参数
    /// * `id` — 算子唯一标识符。
    pub fn new(id: &str) -> Self {
        Self {
            id: id.into(),
            last: std::sync::Arc::new(std::sync::Mutex::new(None)),
        }
    }
    /// 返回最近一次存储的输出图像（如果有）。
    ///
    /// 如果锁被污染（`poisoned`），返回 `None`。
    pub fn last(&self) -> Option<SharedImage> {
        self.last.lock().ok().and_then(|g| g.clone())
    }
}
impl ImageOp for MemoryOutput {
    fn id(&self) -> &str {
        &self.id
    }
    fn schema(&self) -> &Value {
        Box::leak(Box::new(
            serde_json::json!({"type":"object","properties":{}}),
        ))
    }
    fn params(&self) -> &Value {
        Box::leak(Box::new(serde_json::json!({})))
    }
    fn set_params(&mut self, _: Value) -> Result<(), crate::errors::SchemaError> {
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn process(
        &self,
        _: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("output 需要上游 input".into()))?
            .clone();
        *self
            .last
            .lock()
            .map_err(|e| OpError::internal_msg(format!("lock: {e}")))? =
            Some(SharedImage::clone(&img));
        Ok(vec![img])
    }
    fn clone_box(&self) -> Box<dyn ImageOp> {
        Box::new(self.clone())
    }
}

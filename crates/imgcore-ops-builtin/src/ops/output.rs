//! FileOutput 算子:将上游图像写入文件(骨架)。

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, OutputOp};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

/// 文件输出算子。
///
/// 当前仅提供骨架;实际的编解码与写盘逻辑将在后续迭代中实现。
/// `needs_io()` 返回 `true`,表示该算子需要文件 I/O 权限。
#[derive(Serialize, Deserialize, Clone)]
pub struct FileOutput {
    id: String,
    params: Value,
    last_written_ok: bool,
}

impl FileOutput {
    /// 创建文件输出算子。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({"destination": "", "format": "png"}),
            last_written_ok: false,
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::output_schema)
    }
}

impl ImageOp for FileOutput {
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

    fn needs_io(&self) -> bool {
        true
    }

    /// 处理图像：当前尚未实现写盘逻辑，返回 `OpError::NotImplemented`。
    fn process(
        &self,
        _ctx: &mut OpContext,
        _inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        Err(OpError::NotImplemented)
    }
}

impl OutputOp for FileOutput {
    fn destination_path(&self) -> Option<&std::path::Path> {
        self.params
            .get("destination")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(std::path::Path::new)
    }

    fn last_written_ok(&self) -> bool {
        self.last_written_ok
    }
}

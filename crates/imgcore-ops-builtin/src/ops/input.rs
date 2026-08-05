//! ImageInput 算子:支持文件来源与内存来源两种模式。

use imgcore_buffer::{ColorSpaceTag, SharedImage};
use imgcore_ops_sdk::{ImageOp, InputOp, OpContext, OpError, PortMeta};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

/// 图像输入算子。
///
/// - `ImageInput::new()` 创建空输入(尚无可读来源)。
/// - `ImageInput::from_memory(image)` 接受已解码的 `SharedImage`，
///   调用 `process()` 直接返回该图像,可用于 E2E 测试与内存管道。
#[derive(Serialize, Deserialize, Clone)]
pub struct ImageInput {
    id: String,
    params: Value,
    memory_image: Option<SharedImage>,
}

impl ImageInput {
    /// 创建一个空输入算子(无文件路径、无内存图像)。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({"source": ""}),
            memory_image: None,
        }
    }

    /// 从内存中已有图像创建输入算子。
    pub fn from_memory(id: impl Into<String>, image: SharedImage) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({"source": ""}),
            memory_image: Some(image),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::input_schema)
    }
}

impl ImageOp for ImageInput {
    fn id(&self) -> &str {
        &self.id
    }

    fn schema(&self) -> &Value {
        Self::schema_static()
    }

    fn params(&self) -> &Value {
        &self.params
    }

    fn set_params(&mut self, mut params: Value) -> Result<(), imgcore_ops_sdk::SchemaError> {
        // 先合并 schema 默认值再校验（audit F19：set_params 从不执行 schema 校验）。
        imgcore_schema::fill_defaults(Self::schema_static(), &mut params);
        imgcore_schema::validate(Self::schema_static(), &params)
            .map_err(|e| imgcore_ops_sdk::SchemaError::ValidationError(e.to_string()))?;
        self.params = params;
        Ok(())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    /// 输入算子无输入端口，单输出端口 `out`。
    fn outputs_meta(&self) -> &[PortMeta] {
        static OUT: OnceLock<Vec<PortMeta>> = OnceLock::new();
        OUT.get_or_init(|| vec![PortMeta::new("out", 4, ColorSpaceTag::Srgb)])
    }

    fn clone_box(&self) -> Box<dyn imgcore_ops_sdk::ImageOp> {
        Box::new(self.clone())
    }

    /// 处理图像：返回内存中的图像（若存在），否则返回 `OpError::NotImplemented`。
    fn process(
        &self,
        _ctx: &mut OpContext,
        _inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let start = std::time::Instant::now();
        match &self.memory_image {
            Some(img) => {
                let duration_ms = start.elapsed().as_millis() as u64;
                tracing::info!(
                    code = "op_process",
                    op_id = %self.id(),
                    duration_ms = duration_ms,
                    "operator process",
                );
                Ok(vec![SharedImage::clone(img)])
            }
            None => Err(OpError::NotImplemented),
        }
    }
}

impl InputOp for ImageInput {
    fn source_path(&self) -> Option<&std::path::PathBuf> {
        None
    }
}

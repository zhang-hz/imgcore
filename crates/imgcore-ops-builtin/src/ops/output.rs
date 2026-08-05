//! FileOutput 算子:将上游图像写入文件(骨架)。
//!
//! 骨架算子仅承担注册与前端展示(image.output);实际写盘由执行层
//! (imgcore-tasks::execution)以持 codec registry 的写盘节点替代,
//! 与 image.input → MemoryInput 的替代策略对称(见 audit F20)。

use imgcore_buffer::{ColorSpaceTag, SharedImage};
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, OutputOp, PortMeta};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

/// 文件输出算子(骨架)。
///
/// 无 codec registry 可访问,`process` 恒返回 `OpError::NotImplemented`;
/// 管线执行路径不会触达本实现——执行层在 build 期以持 registry 的写盘
/// 节点替换 image.output(destination 未配置时 build 期报可读错误)。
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

    /// 输出算子单输入端口 `in`，无输出端口。
    fn inputs_meta(&self) -> &[PortMeta] {
        static IN: OnceLock<Vec<PortMeta>> = OnceLock::new();
        IN.get_or_init(|| vec![PortMeta::new("in", 4, ColorSpaceTag::Srgb)])
    }

    fn clone_box(&self) -> Box<dyn imgcore_ops_sdk::ImageOp> {
        Box::new(self.clone())
    }

    fn needs_io(&self) -> bool {
        true
    }

    /// 处理图像：骨架无 codec registry，恒返回 `OpError::NotImplemented`。
    /// 真实写盘由执行层（imgcore-tasks::execution）的写盘节点承接（audit F20）。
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

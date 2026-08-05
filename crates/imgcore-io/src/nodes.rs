use crate::CodecRegistry;
use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

static SCHEMA_OBJECT: std::sync::OnceLock<Value> = std::sync::OnceLock::new();

fn schema_object() -> &'static Value {
    SCHEMA_OBJECT.get_or_init(|| serde_json::json!({"type":"object"}))
}

pub struct FileInput {
    path: PathBuf,
    registry: Arc<CodecRegistry>,
    params: Value,
}

impl FileInput {
    pub fn new(path: PathBuf, registry: Arc<CodecRegistry>) -> Self {
        Self {
            path,
            registry,
            params: serde_json::json!({}),
        }
    }
}

impl ImageOp for FileInput {
    fn id(&self) -> &str {
        "file_input"
    }
    fn schema(&self) -> &Value {
        schema_object()
    }
    fn params(&self) -> &Value {
        &self.params
    }
    fn set_params(&mut self, p: Value) -> Result<(), imgcore_ops_sdk::SchemaError> {
        self.params = p;
        Ok(())
    }
    fn needs_io(&self) -> bool {
        true
    }

    fn process(
        &self,
        _ctx: &mut OpContext,
        _inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .map_err(|e| OpError::internal_msg(e.to_string()))?;
        let (img, _meta) = rt
            .block_on(self.registry.read(&self.path))
            .map_err(|e| OpError::IoError(e.to_string()))?;
        Ok(vec![img])
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn clone_box(&self) -> Box<dyn ImageOp> {
        Box::new(Self {
            path: self.path.clone(),
            registry: self.registry.clone(),
            params: self.params.clone(),
        })
    }
}

pub struct FileOutput {
    path: PathBuf,
    registry: Arc<CodecRegistry>,
    params: Value,
}

impl FileOutput {
    pub fn new(path: PathBuf, registry: Arc<CodecRegistry>) -> Self {
        Self {
            path,
            registry,
            params: serde_json::json!({}),
        }
    }
}

impl ImageOp for FileOutput {
    fn id(&self) -> &str {
        "file_output"
    }
    fn schema(&self) -> &Value {
        schema_object()
    }
    fn params(&self) -> &Value {
        &self.params
    }
    fn set_params(&mut self, p: Value) -> Result<(), imgcore_ops_sdk::SchemaError> {
        self.params = p;
        Ok(())
    }

    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("file_output needs input".into()))?;
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .map_err(|e| OpError::internal_msg(e.to_string()))?;
        // F21：经 write_with_params 透传本节点 params（quality/compression 等）。
        // 元数据：ImageOp 接口不携带 MetaDataBag，此处保持空 bag（writer 层
        // 已支持非空 bag 的 EXIF 嵌入，待上游接线）。
        rt.block_on(
            self.registry
                .write_with_params(&self.path, img, &imgcore_meta::MetaDataBag::new(), &self.params),
        )
        .map_err(|e| OpError::IoError(e.to_string()))?;
        Ok(inputs.to_vec())
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn clone_box(&self) -> Box<dyn ImageOp> {
        Box::new(Self {
            path: self.path.clone(),
            registry: self.registry.clone(),
            params: self.params.clone(),
        })
    }
}

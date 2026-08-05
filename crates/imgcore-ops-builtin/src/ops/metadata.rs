//! MetadataNode 算子: 元数据编辑（显式拒绝，非 pass-through）。

use imgcore_buffer::{ColorSpaceTag, SharedImage};
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, PortMeta};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

/// 端口元信息：单输入 `in` / 单输出 `out`（与前端连接约定一致）。
fn port_meta() -> (Vec<PortMeta>, Vec<PortMeta>) {
    let input = PortMeta::new("in", 4, ColorSpaceTag::Srgb);
    let output = PortMeta::new("out", 4, ColorSpaceTag::Srgb);
    (vec![input], vec![output])
}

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

    fn inputs_meta(&self) -> &[PortMeta] {
        static META: OnceLock<(Vec<PortMeta>, Vec<PortMeta>)> = OnceLock::new();
        &META.get_or_init(port_meta).0
    }
    fn outputs_meta(&self) -> &[PortMeta] {
        static META: OnceLock<(Vec<PortMeta>, Vec<PortMeta>)> = OnceLock::new();
        &META.get_or_init(port_meta).1
    }

    fn clone_box(&self) -> Box<dyn imgcore_ops_sdk::ImageOp> {
        Box::new(self.clone())
    }

    /// 处理图像：audit F33 明确拒绝——元数据写入需要 codec writer 的
    /// 元数据路径（imgcore-io registry.write 的 MetaDataBag），算子层无
    /// 该访问通道（不可达），故 tag/value 非空时返回明确的不支持错误，
    /// 不再静默忽略参数（此前为 pass-through）。
    ///
    /// 空参数（默认 tag/value 均为空串）保持恒等通过，兼容只读管线。
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let start = std::time::Instant::now();
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;

        let tag = self.params["tag"].as_str().unwrap_or("");
        let value = self.params["value"].as_str().unwrap_or("");
        if !tag.is_empty() || !value.is_empty() {
            return Err(OpError::InvalidParam(format!(
                "metadata editing is not supported by the MetadataNode operator \
                 (tag={tag:?}, value={value:?}); metadata write requires the codec \
                 writer path (imgcore-io MetaDataBag), which is unavailable in the \
                 operator layer"
            )));
        }

        let duration_ms = start.elapsed().as_millis() as u64;
        tracing::info!(
            code = "op_process",
            op_id = %self.id(),
            duration_ms = duration_ms,
            "operator process",
        );
        Ok(vec![SharedImage::clone(img)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use imgcore_buffer::ImageF32;
    use std::sync::Arc;

    /// 默认（空 tag/value）恒等通过。
    #[test]
    fn test_default_passthrough() {
        let img = ImageF32::new(2, 2, 4, ColorSpaceTag::Srgb).unwrap();
        let op = MetadataNode::new("t");
        let out = op.process(&mut OpContext::default(), &[Arc::new(img)]).unwrap();
        assert_eq!(out.len(), 1);
    }

    /// tag/value 非空时明确拒绝（audit F33：不再静默忽略参数）。
    #[test]
    fn test_nonempty_rejected() {
        let img = ImageF32::new(2, 2, 4, ColorSpaceTag::Srgb).unwrap();
        let mut op = MetadataNode::new("t");
        op.set_params(serde_json::json!({"tag": "Artist", "value": "me"}))
            .unwrap();
        let err = op.process(&mut OpContext::default(), &[Arc::new(img)]).unwrap_err();
        assert!(
            matches!(err, OpError::InvalidParam(_)),
            "must return a clear unsupported error: {err}"
        );
    }
}

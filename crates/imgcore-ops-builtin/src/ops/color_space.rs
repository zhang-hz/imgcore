//! ColorSpace 算子: 色彩空间转换（真实转换经 imgcore-color 的 IccTransform）。

use imgcore_buffer::{cow_clone_for_write, ColorSpaceTag, SharedImage};
use imgcore_color::{ColorIntent, IccTransform};
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, PortMeta};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::str::FromStr;
use std::sync::Arc;
use std::sync::OnceLock;

/// 端口元信息：单输入 `in` / 单输出 `out`（与前端连接约定一致）。
fn port_meta() -> (Vec<PortMeta>, Vec<PortMeta>) {
    let input = PortMeta::new("in", 4, ColorSpaceTag::Srgb);
    let output = PortMeta::new("out", 4, ColorSpaceTag::Srgb);
    (vec![input], vec![output])
}

/// ColorSpace 色彩空间转换算子。
#[derive(Serialize, Deserialize, Clone)]
pub struct ColorSpace {
    id: String,
    params: Value,
}

impl ColorSpace {
    /// 创建 ColorSpace 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "from": "srgb",
                "to": "srgb",
                "intent": "relative"
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::color_space_schema)
    }
}

impl ImageOp for ColorSpace {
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

    /// 处理图像：经 [`IccTransform::transform_builtin`] 在源/目标色彩空间间
    /// 做真实 ICC 转换（audit F33：此前为 pass-through，参数被完全忽略）。
    ///
    /// `from == to` 时直接返回输入（恒等，避免无谓的 lcms 开销）。
    /// 输出像素 clamp [0,1]，Alpha 保持不变（IccTransform 内部保证）。
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let start = std::time::Instant::now();
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;

        let from_str = self.params["from"].as_str().unwrap_or("srgb");
        let to_str = self.params["to"].as_str().unwrap_or("srgb");
        let from = ColorSpaceTag::from_str(from_str)
            .map_err(|e| OpError::InvalidParam(format!("from: {e}")))?;
        let to = ColorSpaceTag::from_str(to_str)
            .map_err(|e| OpError::InvalidParam(format!("to: {e}")))?;

        let output = if from == to {
            // 恒等：audit F24——COW 语义（唯一所有权零拷贝复用，共享时深拷贝），
            // 替代整幅深拷贝 clone()；下游首次写入时按需拷贝。
            cow_clone_for_write(img).map_err(|e| {
                OpError::InvalidInput(format!("color identity clone failed: {e}"))
            })?
        } else {
            let intent = match self.params["intent"].as_str().unwrap_or("relative") {
                "perceptual" => ColorIntent::Perceptual,
                "saturation" => ColorIntent::Saturation,
                "absolute" => ColorIntent::AbsoluteColorimetric,
                _ => ColorIntent::RelativeColorimetric,
            };
            Arc::new(
                IccTransform::transform_builtin(img, from, to, intent)
                    .map_err(|e| OpError::InvalidParam(format!("color transform failed: {e}")))?,
            )
        };

        let duration_ms = start.elapsed().as_millis() as u64;
        tracing::info!(
            code = "op_process",
            op_id = %self.id(),
            duration_ms = duration_ms,
            "operator process",
        );
        Ok(vec![output])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use imgcore_buffer::ImageF32;

    /// srgb → srgb 恒等：不经过 lcms，输出与输入一致。
    #[test]
    fn test_srgb_to_srgb_identity() {
        let mut img = ImageF32::new(2, 2, 4, ColorSpaceTag::Srgb).unwrap();
        img.pixel_mut(0, 0).copy_from_slice(&[0.4, 0.5, 0.6, 0.42]);
        let mut op = ColorSpace::new("t");
        op.set_params(serde_json::json!({"from": "srgb", "to": "srgb"}))
            .unwrap();
        let out = op.process(&mut OpContext::default(), &[Arc::new(img)]).unwrap();
        let px = out[0].pixel(0, 0);
        assert!((px[0] - 0.4).abs() < 1e-6);
        assert!((px[1] - 0.5).abs() < 1e-6);
        assert!((px[2] - 0.6).abs() < 1e-6);
        assert!((px[3] - 0.42).abs() < 1e-6, "alpha mutated");
    }

    /// 非恒等转换必须真实执行（audit F33 死参数回归）：尺寸保持、成功返回。
    #[test]
    fn test_real_conversion_runs() {
        let mut img = ImageF32::new(4, 4, 4, ColorSpaceTag::Srgb).unwrap();
        for y in 0..4 {
            for x in 0..4 {
                img.pixel_mut(x, y).copy_from_slice(&[0.3, 0.5, 0.7, 1.0]);
            }
        }
        let mut op = ColorSpace::new("t");
        op.set_params(serde_json::json!({"from": "srgb", "to": "display_p3", "intent": "relative"}))
            .unwrap();
        let out = op.process(&mut OpContext::default(), &[Arc::new(img)]).unwrap();
        let o = out[0].as_ref();
        assert_eq!((o.width(), o.height(), o.channels()), (4, 4, 4));
        let px = o.pixel(0, 0);
        for c in 0..4 {
            assert!(
                (0.0..=1.0).contains(&px[c]),
                "ch {c} out of range: {}",
                px[c]
            );
        }
        assert!((px[3] - 1.0).abs() < 1e-5, "alpha mutated: {}", px[3]);
    }
}

//! WhiteBalance 算子: 色温 + 色调。

use imgcore_buffer::{cow_clone_for_write_mut, ColorSpaceTag, SharedImage};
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

/// WhiteBalance 白平衡(色温+色调)算子。
#[derive(Serialize, Deserialize, Clone)]
pub struct WhiteBalance {
    id: String,
    params: Value,
}

impl WhiteBalance {
    /// 创建 WhiteBalance 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "temperature": 6500.0,
                "tint": 0.0
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::white_balance_schema)
    }
}

impl ImageOp for WhiteBalance {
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

    /// 处理图像：基于色温与色调参数调整白平衡。
    ///
    /// 逐通道乘数近似：色温影响红/蓝（暖色温增红减蓝），色调影响绿/品红
    /// （audit F19：tint 此前被读取但从未使用）。输出 clamp [0,1]，Alpha
    /// 通道保持不变。
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let start = std::time::Instant::now();
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;
        let temp = self.params["temperature"].as_f64().unwrap_or(6500.0) as f32;
        let tint = self.params["tint"].as_f64().unwrap_or(0.0) as f32;

        // 色温乘数：温度高于 6500K 增红减蓝，低于则相反。
        let temp_frac = (temp - 6500.0) / 3500.0; // schema 范围 [2000,10000] → [-1.29, 1.0]
        let r_t = 1.0 + temp_frac * 0.1;
        let b_t = 1.0 - temp_frac * 0.1;
        // 色调乘数：tint ∈ [-100,100] 映射到 [-0.1, 0.1]；
        // 正值偏品红（红/蓝增、绿减），负值偏绿（绿增、红/蓝减）。
        let tint_frac = (tint / 100.0) * 0.1;
        let r_mult = r_t * (1.0 + tint_frac);
        let g_mult = 1.0 - tint_frac;
        let b_mult = b_t * (1.0 + tint_frac);

        // audit F24：按需拷贝——唯一所有权时零拷贝原地写（executor 单消费者
        // 取所有权后，管线链上除首个算子外全程零拷贝），共享时深拷贝。
        let (output, _) = cow_clone_for_write_mut(img, |out_mut| {
            let w = out_mut.width();
            let h = out_mut.height();
            let stride = out_mut.stride_pixels() as usize;
            let ch = out_mut.channels() as usize;
            let pixels = out_mut.as_slice_mut();

            for y in 0..h {
                for x in 0..w {
                    let start = y as usize * stride + x as usize * ch;
                    if ch >= 1 {
                        pixels[start] = (pixels[start] * r_mult).clamp(0.0, 1.0);
                    }
                    if ch >= 2 {
                        pixels[start + 1] = (pixels[start + 1] * g_mult).clamp(0.0, 1.0);
                    }
                    if ch >= 3 {
                        pixels[start + 2] = (pixels[start + 2] * b_mult).clamp(0.0, 1.0);
                    }
                    // Alpha (index 3 if ch >= 4) remains unchanged.
                }
            }
        })
        .map_err(|e| OpError::internal_msg(format!("cow clone failed: {e}")))?;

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
    use std::sync::Arc;
    use super::*;
    use imgcore_buffer::ImageF32;

    fn make_img(rgb: [f32; 3]) -> SharedImage {
        let mut img = ImageF32::new(1, 1, 4, ColorSpaceTag::Srgb).unwrap();
        img.pixel_mut(0, 0)
            .copy_from_slice(&[rgb[0], rgb[1], rgb[2], 0.42]);
        Arc::new(img)
    }

    fn run(op: &mut WhiteBalance, rgb: [f32; 3]) -> [f32; 4] {
        let out = op.process(&mut OpContext::default(), &[make_img(rgb)]).unwrap();
        let px = out[0].pixel(0, 0);
        [px[0], px[1], px[2], px[3]]
    }

    /// tint 必须生效（audit F19 死参数回归）：tint>0 偏品红（r/b 增、g 减）。
    #[test]
    fn test_tint_effective() {
        let mut op = WhiteBalance::new("t");
        op.set_params(serde_json::json!({"temperature": 6500.0, "tint": 50.0}))
            .unwrap();
        let px = run(&mut op, [0.5, 0.5, 0.5]);
        assert!(px[0] > 0.5 + 1e-4, "R should rise with positive tint: {}", px[0]);
        assert!(px[1] < 0.5 - 1e-4, "G should fall with positive tint: {}", px[1]);
        assert!(px[2] > 0.5 + 1e-4, "B should rise with positive tint: {}", px[2]);

        let mut op2 = WhiteBalance::new("t2");
        op2.set_params(serde_json::json!({"temperature": 6500.0, "tint": -50.0}))
            .unwrap();
        let px2 = run(&mut op2, [0.5, 0.5, 0.5]);
        assert!(px2[0] < 0.5 - 1e-4, "R should fall with negative tint: {}", px2[0]);
        assert!(px2[1] > 0.5 + 1e-4, "G should rise with negative tint: {}", px2[1]);
        assert!(px2[2] < 0.5 - 1e-4, "B should fall with negative tint: {}", px2[2]);
    }

    /// 色温生效（audit F19 死参数回归）：高色温偏暖（增红减蓝），
    /// 低色温偏冷（减红增蓝）——与既有近似公式语义一致。
    #[test]
    fn test_temperature_effective() {
        let mut op = WhiteBalance::new("t");
        op.set_params(serde_json::json!({"temperature": 9000.0, "tint": 0.0}))
            .unwrap();
        let px = run(&mut op, [0.5, 0.5, 0.5]);
        assert!(px[0] > 0.5 + 1e-4, "R should rise at high temp: {}", px[0]);
        assert!(px[2] < 0.5 - 1e-4, "B should fall at high temp: {}", px[2]);

        let mut op2 = WhiteBalance::new("t2");
        op2.set_params(serde_json::json!({"temperature": 3000.0, "tint": 0.0}))
            .unwrap();
        let px2 = run(&mut op2, [0.5, 0.5, 0.5]);
        assert!(px2[0] < 0.5 - 1e-4, "R should fall at low temp: {}", px2[0]);
        assert!(px2[2] > 0.5 + 1e-4, "B should rise at low temp: {}", px2[2]);
    }

    /// 输出必须 clamp 到 [0,1]（audit F19），alpha 保持不变。
    #[test]
    fn test_output_clamped_and_alpha_preserved() {
        let mut op = WhiteBalance::new("t");
        // 极限色温 + 极限 tint 使乘数远大于 1
        op.set_params(serde_json::json!({"temperature": 10000.0, "tint": 100.0}))
            .unwrap();
        let px = run(&mut op, [1.0, 1.0, 1.0]);
        for c in 0..3 {
            assert!(px[c] <= 1.0 + 1e-6, "ch {c} must clamp: {}", px[c]);
            assert!(px[c] >= 0.0 - 1e-6, "ch {c} must clamp: {}", px[c]);
        }
        assert!((px[3] - 0.42).abs() < 1e-6, "alpha mutated: {}", px[3]);
    }
}

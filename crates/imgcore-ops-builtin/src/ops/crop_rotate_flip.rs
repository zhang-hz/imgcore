//! CropRotateFlip 算子: 裁剪 / 旋转 / 翻转。

use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, PortMeta};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::Arc;
use std::sync::OnceLock;

/// 端口元信息：单输入 `in` / 单输出 `out`（与前端连接约定一致）。
fn port_meta() -> (Vec<PortMeta>, Vec<PortMeta>) {
    let input = PortMeta::new("in", 4, ColorSpaceTag::Srgb);
    let output = PortMeta::new("out", 4, ColorSpaceTag::Srgb);
    (vec![input], vec![output])
}

/// CropRotateFlip 裁剪/翻转几何算子。
#[derive(Serialize, Deserialize, Clone)]
pub struct CropRotateFlip {
    id: String,
    params: Value,
}

impl CropRotateFlip {
    /// 创建 CropRotateFlip 算子实例。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "x": 0,
                "y": 0,
                "width": 0,
                "height": 0,
                "angle": 0.0,
                "flip_h": false,
                "flip_v": false
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::crop_rotate_flip_schema)
    }
}

impl ImageOp for CropRotateFlip {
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

    /// 处理图像：先旋转（angle 取整到最近 90° 倍数，audit F19：原为 stub），
    /// 再按 (x, y, width, height) 裁剪，最后水平/垂直翻转。
    ///
    /// `width`/`height` 为 0 时回退旋转后图像尺寸（修复默认 0x0 裁剪的
    /// ZeroDimension 崩溃路径）。若裁剪尺寸与输入一致且无翻转，直接克隆
    /// 原图以避免不必要的数据拷贝。
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let start = std::time::Instant::now();
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;

        let angle = self.params["angle"].as_f64().unwrap_or(0.0);
        let flip_h = self.params["flip_h"].as_bool().unwrap_or(false);
        let flip_v = self.params["flip_v"].as_bool().unwrap_or(false);

        // 旋转：取整到最近 90° 倍数（0/90/180/270；schema 范围 [0,360]）。
        let rot_steps = (angle / 90.0).round() as i32;
        let rot_steps = rot_steps.rem_euclid(4) as u8;
        // audit F24：无旋转时零拷贝借用输入（rotated 仅被只读使用——裁剪/翻转
        // 逐个像素拷贝进新图），替代整幅深拷贝 clone()；旋转时分配新图。
        let rotated: SharedImage = if rot_steps == 0 {
            SharedImage::clone(img)
        } else {
            Arc::new(rotate_image(img, rot_steps)?)
        };

        let crop_x = self.params["x"].as_u64().unwrap_or(0) as u32;
        let crop_y = self.params["y"].as_u64().unwrap_or(0) as u32;
        // width/height 为 0（new() 默认值 / 未设置）→ 回退旋转后尺寸。
        let mut crop_w = match self.params["width"].as_u64() {
            Some(w) if w > 0 => w as u32,
            _ => rotated.width(),
        };
        let mut crop_h = match self.params["height"].as_u64() {
            Some(h) if h > 0 => h as u32,
            _ => rotated.height(),
        };

        // Clamp crop to rotated image bounds.
        if crop_x >= rotated.width() || crop_y >= rotated.height() {
            return Err(OpError::InvalidParam("crop origin out of bounds".into()));
        }
        crop_w = crop_w.min(rotated.width() - crop_x);
        crop_h = crop_h.min(rotated.height() - crop_y);

        // When crop dimensions match the input exactly and no flips, just clone.
        if rot_steps == 0
            && crop_w == rotated.width()
            && crop_h == rotated.height()
            && !flip_h
            && !flip_v
        {
            let duration_ms = start.elapsed().as_millis() as u64;
            tracing::info!(
                code = "op_process",
                op_id = %self.id(),
                duration_ms = duration_ms,
                "operator process",
            );
            return Ok(vec![SharedImage::clone(img)]);
        }

        let mut output = ImageF32::new(crop_w, crop_h, rotated.channels(), rotated.color_space())
            .map_err(|e| OpError::internal_msg(e.to_string()))?;

        let in_stride = rotated.stride_pixels() as usize;
        let out_stride = output.stride_pixels() as usize;
        let ch = rotated.channels() as usize;
        let in_pixels = rotated.as_slice();
        let out_pixels = output.as_slice_mut();

        for out_y in 0..crop_h {
            // Apply vertical flip during source Y lookup.
            let src_y = if flip_v { crop_h - 1 - out_y } else { out_y } + crop_y;
            for out_x in 0..crop_w {
                // Apply horizontal flip during source X lookup.
                let src_x = if flip_h { crop_w - 1 - out_x } else { out_x } + crop_x;
                let in_start = src_y as usize * in_stride + src_x as usize * ch;
                let out_start = out_y as usize * out_stride + out_x as usize * ch;
                out_pixels[out_start..out_start + ch]
                    .copy_from_slice(&in_pixels[in_start..in_start + ch]);
            }
        }

        let duration_ms = start.elapsed().as_millis() as u64;
        tracing::info!(
            code = "op_process",
            op_id = %self.id(),
            duration_ms = duration_ms,
            "operator process",
        );
        Ok(vec![Arc::new(output)])
    }
}

/// 按 90° 步进旋转图像（`steps` ∈ {1=顺时针90°, 2=180°, 3=逆时针90°}）。
///
/// 90°/270° 旋转后宽高交换；像素逐个拷贝（行 padding 由 stride 处理）。
fn rotate_image(img: &ImageF32, steps: u8) -> Result<ImageF32, OpError> {
    let w = img.width();
    let h = img.height();
    let swap = steps == 1 || steps == 3;
    let mut out = ImageF32::new(
        if swap { h } else { w },
        if swap { w } else { h },
        img.channels(),
        img.color_space(),
    )
    .map_err(|e| OpError::internal_msg(e.to_string()))?;

    let in_stride = img.stride_pixels() as usize;
    let out_stride = out.stride_pixels() as usize;
    let ch = img.channels() as usize;
    let in_pixels = img.as_slice();
    let out_pixels = out.as_slice_mut();

    for y in 0..h {
        for x in 0..w {
            // 源 (x, y) → 目标 (ox, oy)
            let (ox, oy) = match steps {
                1 => (h - 1 - y, x), // 顺时针 90°
                2 => (w - 1 - x, h - 1 - y), // 180°
                3 => (y, w - 1 - x), // 逆时针 90°
                _ => unreachable!("steps normalized to 1..=3"),
            };
            let in_start = y as usize * in_stride + x as usize * ch;
            let out_start = oy as usize * out_stride + ox as usize * ch;
            out_pixels[out_start..out_start + ch]
                .copy_from_slice(&in_pixels[in_start..in_start + ch]);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use imgcore_ops_sdk::OpContext;

    fn make_ident(w: u32, h: u32) -> SharedImage {
        // 每个像素写入 (r, g, b, a) = (x 归一化, y 归一化, x+y, 1.0) 以区分位置
        let mut img = ImageF32::new(w, h, 4, ColorSpaceTag::Srgb).unwrap();
        for y in 0..h {
            for x in 0..w {
                img.pixel_mut(x, y)
                    .copy_from_slice(&[x as f32, y as f32, (x + y) as f32, 1.0]);
            }
        }
        Arc::new(img)
    }

    fn px(img: &ImageF32, x: u32, y: u32) -> [f32; 4] {
        let p = img.pixel(x, y);
        [p[0], p[1], p[2], p[3]]
    }

    /// angle=90 旋转：尺寸交换且像素落位正确（audit F19 死参数回归）。
    #[test]
    fn test_rotate_90() {
        let img = make_ident(3, 2); // 3x2
        let mut op = CropRotateFlip::new("t");
        op.set_params(serde_json::json!({"angle": 90.0, "width": 0, "height": 0}))
            .unwrap();
        let out = op.process(&mut OpContext::default(), &[img]).unwrap();
        let o = out[0].as_ref();
        assert_eq!((o.width(), o.height()), (2, 3), "90° 应交换宽高");
        // 顺时针 90°：in(0,0) → out(1,0)；in(0,1) → out(0,0)
        assert_eq!(px(o, 1, 0), [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(px(o, 0, 0), [0.0, 1.0, 1.0, 1.0]);
    }

    /// angle=180 旋转：尺寸不变且像素镜像。
    #[test]
    fn test_rotate_180() {
        let img = make_ident(2, 2);
        let mut op = CropRotateFlip::new("t");
        op.set_params(serde_json::json!({"angle": 180.0}))
            .unwrap();
        let out = op.process(&mut OpContext::default(), &[img]).unwrap();
        let o = out[0].as_ref();
        assert_eq!((o.width(), o.height()), (2, 2));
        // in(1,1) → out(0,0)
        assert_eq!(px(o, 0, 0), [1.0, 1.0, 2.0, 1.0]);
    }

    /// angle=270（-90 语义）旋转。
    #[test]
    fn test_rotate_270() {
        let img = make_ident(3, 2);
        let mut op = CropRotateFlip::new("t");
        op.set_params(serde_json::json!({"angle": 270.0}))
            .unwrap();
        let out = op.process(&mut OpContext::default(), &[img]).unwrap();
        let o = out[0].as_ref();
        assert_eq!((o.width(), o.height()), (2, 3));
        // 逆时针 90°：in(0,0) → out(0,2)
        assert_eq!(px(o, 0, 2), [0.0, 0.0, 0.0, 1.0]);
    }

    /// width/height=0（new() 默认）回退输入尺寸：不再产出 0x0（audit F19）。
    #[test]
    fn test_default_crop_size_falls_back_to_full() {
        let img = make_ident(5, 7);
        let op = CropRotateFlip::new("t"); // 默认 width=0, height=0
        let out = op.process(&mut OpContext::default(), &[img]).unwrap();
        let o = out[0].as_ref();
        assert_eq!((o.width(), o.height()), (5, 7));
        // 且应为恒等输出
        assert_eq!(px(o, 3, 4), [3.0, 4.0, 7.0, 1.0]);
    }

    /// 旋转 + 裁剪组合：在旋转后图像上按 (x,y,w,h) 裁剪。
    #[test]
    fn test_rotate_then_crop() {
        let img = make_ident(3, 2);
        let mut op = CropRotateFlip::new("t");
        // 旋转 90° 后为 2x3，裁剪 (0,0,2,2)
        op.set_params(serde_json::json!({"angle": 90.0, "x": 0, "y": 0, "width": 2, "height": 2}))
            .unwrap();
        let out = op.process(&mut OpContext::default(), &[img]).unwrap();
        let o = out[0].as_ref();
        assert_eq!((o.width(), o.height()), (2, 2));
        assert_eq!(px(o, 0, 0), [0.0, 1.0, 1.0, 1.0]); // 旋转后 (0,0)
    }
}

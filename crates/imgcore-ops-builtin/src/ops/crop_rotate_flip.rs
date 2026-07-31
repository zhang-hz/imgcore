//! CropRotateFlip 算子: 裁剪 / 翻转 (旋转为 stub)。

use imgcore_buffer::{ImageF32, SharedImage};
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::Arc;
use std::sync::OnceLock;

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

    /// 处理图像：执行裁剪与水平/垂直翻转。
    ///
    /// 若裁剪尺寸与输入一致且无翻转，直接克隆原图以避免不必要的数据拷贝。
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let start = std::time::Instant::now();
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;

        let crop_x = self.params["x"].as_u64().unwrap_or(0) as u32;
        let crop_y = self.params["y"].as_u64().unwrap_or(0) as u32;
        let mut crop_w = self.params["width"].as_u64().unwrap_or(img.width() as u64) as u32;
        let mut crop_h = self.params["height"]
            .as_u64()
            .unwrap_or(img.height() as u64) as u32;
        let flip_h = self.params["flip_h"].as_bool().unwrap_or(false);
        let flip_v = self.params["flip_v"].as_bool().unwrap_or(false);

        // Clamp crop to image bounds.
        if crop_x >= img.width() || crop_y >= img.height() {
            return Err(OpError::InvalidParam("crop origin out of bounds".into()));
        }
        crop_w = crop_w.min(img.width() - crop_x);
        crop_h = crop_h.min(img.height() - crop_y);

        // When crop dimensions match the input exactly and no flips, just clone.
        if crop_w == img.width() && crop_h == img.height() && !flip_h && !flip_v {
            let duration_ms = start.elapsed().as_millis() as u64;
            tracing::info!(
                code = "op_process",
                op_id = %self.id(),
                duration_ms = duration_ms,
                "operator process",
            );
            return Ok(vec![SharedImage::clone(img)]);
        }

        let mut output = ImageF32::new(crop_w, crop_h, img.channels(), img.color_space())
            .map_err(|e| OpError::internal_msg(e.to_string()))?;

        let in_stride = img.stride_pixels() as usize;
        let out_stride = output.stride_pixels() as usize;
        let ch = img.channels() as usize;
        let in_pixels = img.as_slice();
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

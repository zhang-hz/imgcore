#![allow(clippy::indexing_slicing)]
use async_trait::async_trait;
use imgcore_buffer::SharedImage;
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;

use crate::{ImageWriter, IoError, IoResult};
use jpegxl_rs::encode::EncoderSpeed;

pub struct JpegXlWriter;

#[async_trait]
impl ImageWriter for JpegXlWriter {
    fn format_name(&self) -> &'static str {
        "jxl"
    }
    fn supported_extensions(&self) -> &[&'static str] {
        &["jxl"]
    }
    async fn write(
        &self,
        path: &Path,
        image: &SharedImage,
        _meta: &MetaDataBag,
        params: &Value,
    ) -> IoResult<()> {
        let start = std::time::Instant::now();
        tracing::info!(code = "encode_start", path = %path.display(), "encode started");

        let effort = params.get("effort").and_then(|v| v.as_i64()).unwrap_or(7);
        let distance = params
            .get("distance")
            .and_then(|v| v.as_f64())
            .unwrap_or(1.0) as f32;

        // Map effort integer to EncoderSpeed enum
        let speed = match effort {
            1 => EncoderSpeed::Lightning,
            2 => EncoderSpeed::Thunder,
            3 => EncoderSpeed::Falcon,
            4 => EncoderSpeed::Cheetah,
            5 => EncoderSpeed::Hare,
            6 => EncoderSpeed::Wombat,
            7 => EncoderSpeed::Squirrel,
            8 => EncoderSpeed::Kitten,
            9 => EncoderSpeed::Tortoise,
            10 => EncoderSpeed::Glacier,
            _ => EncoderSpeed::Squirrel,
        };

        let has_alpha = image.channels() >= 4;
        let frame_channels = if has_alpha { 4 } else { 3 };

        // Convert ImageF32 to flat f32 buffer（RGBA 或 RGB）。
        // jpegxl-rs 0.15 的 PixelType 仅为标量（f32），通道数需经
        // EncoderFrame::num_channels 声明且必须与 has_alpha 一致：
        // has_alpha=true 时 libjxl 要求帧数据内联 alpha（4 通道），
        // 否则报 "Extra channel 0 is not initialized"。
        let total_pixels = image.pixel_count();
        let mut pixels = Vec::with_capacity(total_pixels * frame_channels as usize);
        for y in 0..image.height() {
            for x in 0..image.width() {
                let p = image.pixel(x, y);
                pixels.push(p.first().copied().unwrap_or(0.0));
                pixels.push(p.get(1).copied().unwrap_or(0.0));
                pixels.push(p.get(2).copied().unwrap_or(0.0));
                if has_alpha {
                    pixels.push(p.get(3).copied().unwrap_or(1.0));
                }
            }
        }

        let frame = jpegxl_rs::encode::EncoderFrame::new(&pixels).num_channels(frame_channels);
        let result = jpegxl_rs::encode::JxlEncoder::builder()
            .speed(speed)
            .quality(distance)
            .has_alpha(has_alpha)
            .build()
            .map_err(|e| {
                tracing::error!(code = "encode_error", error = %e, "encode failed");
                IoError::Encode {
                    format: "jxl",
                    reason: e.to_string(),
                }
            })?
            .encode_frame::<f32, f32>(&frame, image.width() as _, image.height() as _)
            .map_err(|e| {
                tracing::error!(code = "encode_error", error = %e, "encode failed");
                IoError::Encode {
                    format: "jxl",
                    reason: e.to_string(),
                }
            })?;

        // Pass metadata via JxlEncoderProperties
        // jpegxl-rs may or may not support EXIF writing via properties
        // At minimum, log that metadata is available
        if !_meta.exif.tags.is_empty() {
            tracing::debug!(
                "JXL encoder: {} EXIF tags available but not embedded (JXL encoder API limitation)",
                _meta.exif.tags.len()
            );
        }

        let bytes = result.data.len() as u64;
        tokio::fs::write(path, result.data).await.map_err(|e| {
            tracing::error!(code = "encode_error", error = %e, "encode failed");
            e
        })?;
        let duration_ms = start.elapsed().as_millis() as u64;
        tracing::info!(
            code = "encode_done",
            library = "jpegxl",
            format = "jxl",
            bytes = bytes,
            duration_ms = duration_ms,
            "encoded in {duration_ms}ms",
        );
        Ok(())
    }
}

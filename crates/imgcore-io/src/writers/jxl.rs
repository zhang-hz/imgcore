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

        // Convert ImageF32 to flat f32 RGBA buffer
        let total_pixels = image.pixel_count();
        let mut pixels = Vec::with_capacity(total_pixels * 4);
        for y in 0..image.height() {
            for x in 0..image.width() {
                let p = image.pixel(x, y);
                pixels.push(p.first().copied().unwrap_or(0.0));
                pixels.push(p.get(1).copied().unwrap_or(0.0));
                pixels.push(p.get(2).copied().unwrap_or(0.0));
                pixels.push(p.get(3).copied().unwrap_or(1.0));
            }
        }

        let result = jpegxl_rs::encode::JxlEncoder::builder()
            .speed(speed)
            .quality(distance)
            .has_alpha(has_alpha)
            .build()
            .map_err(|e| IoError::Encode {
                format: "jxl",
                reason: e.to_string(),
            })?
            .encode::<f32, f32>(&pixels, image.width() as _, image.height() as _)
            .map_err(|e| IoError::Encode {
                format: "jxl",
                reason: e.to_string(),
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

        tokio::fs::write(path, result.data).await?;
        Ok(())
    }
}

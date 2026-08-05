use async_trait::async_trait;
use imgcore_buffer::SharedImage;
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;

use crate::{ImageWriter, IoError, IoResult};

/// AVIF 图像编码器。
///
/// F21 修复：基于 `ravif`（rav1e AV1 编码器）实现——旧实现为恒失败存根。
/// 参数：`quality`（0-100，默认 85）、`speed`（默认 5）。
pub struct AvifWriter;

impl AvifWriter {
    /// 将 SharedImage(f32) 转换为 ravif RGBA8 缓冲区。
    fn f32_to_rgba8(img: &SharedImage) -> Vec<ravif::RGBA8> {
        let mut buf = Vec::with_capacity(img.pixel_count());
        for y in 0..img.height() {
            for x in 0..img.width() {
                let p = img.pixel(x, y);
                let r = (p.first().copied().unwrap_or(0.0).clamp(0.0, 1.0) * 255.0) as u8;
                let g = (p.get(1).copied().unwrap_or(0.0).clamp(0.0, 1.0) * 255.0) as u8;
                let b = (p.get(2).copied().unwrap_or(0.0).clamp(0.0, 1.0) * 255.0) as u8;
                let a = (p.get(3).copied().unwrap_or(1.0).clamp(0.0, 1.0) * 255.0) as u8;
                buf.push(ravif::RGBA8::new(r, g, b, a));
            }
        }
        buf
    }
}

#[async_trait]
impl ImageWriter for AvifWriter {
    fn format_name(&self) -> &'static str {
        "avif"
    }
    fn supported_extensions(&self) -> &[&'static str] {
        &["avif"]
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

        // F21：参数生效——quality 钳制到 [0,100]，speed 取 [0,10]
        let raw_quality = params.get("quality").and_then(|v| v.as_f64()).unwrap_or(85.0);
        let quality = raw_quality.clamp(0.0, 100.0) as f32;
        let raw_speed = params.get("speed").and_then(|v| v.as_i64()).unwrap_or(5);
        let speed = raw_speed.clamp(0, 10) as u8;

        let pixels = Self::f32_to_rgba8(image);
        let width = image.width() as usize;
        let height = image.height() as usize;

        let encoded = ravif::Encoder::new()
            .with_quality(quality)
            .with_speed(speed)
            .encode_rgba(ravif::Img::new(&pixels, width, height))
            .map_err(|e| {
                tracing::error!(code = "encode_error", error = %e, "encode failed");
                IoError::Encode {
                    format: "avif",
                    reason: e.to_string(),
                }
            })?;

        tokio::fs::write(path, &encoded.avif_file)
            .await
            .map_err(|e| {
                tracing::error!(code = "encode_error", error = %e, "encode failed");
                let os_error = e.raw_os_error();
                IoError::Io {
                    message: e.to_string(),
                    kind: format!("{:?}", e.kind()),
                    os_error,
                }
            })?;

        let duration_ms = start.elapsed().as_millis() as u64;
        let bytes = encoded.avif_file.len() as u64;
        tracing::info!(
            code = "encode_done",
            library = "ravif",
            format = "avif",
            bytes = bytes,
            duration_ms = duration_ms,
            "encoded in {duration_ms}ms",
        );
        Ok(())
    }
}

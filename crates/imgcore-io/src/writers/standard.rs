use async_trait::async_trait;
use imgcore_buffer::SharedImage;
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;

use crate::{ImageWriter, IoError, IoResult};

/// 基于 `image` crate 的标准图像编码器。
pub struct StdImageWriter;

impl StdImageWriter {
    /// 将 SharedImage(f32) 转换为 u8 RGBA 缓冲区。
    fn f32_to_rgba8(img: &SharedImage) -> Vec<u8> {
        let total = img.pixel_count() * 4;
        let mut buf = vec![0u8; total];
        for y in 0..img.height() {
            for x in 0..img.width() {
                let p = img.pixel(x, y);
                let idx = (y * img.width() + x) as usize * 4;
                buf[idx] = (p.first().copied().unwrap_or(0.0).clamp(0.0, 1.0) * 255.0) as u8;
                buf[idx + 1] = (p.get(1).copied().unwrap_or(0.0).clamp(0.0, 1.0) * 255.0) as u8;
                buf[idx + 2] = (p.get(2).copied().unwrap_or(0.0).clamp(0.0, 1.0) * 255.0) as u8;
                buf[idx + 3] = (p.get(3).copied().unwrap_or(1.0).clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
        buf
    }
}

#[async_trait]
impl ImageWriter for StdImageWriter {
    fn format_name(&self) -> &'static str {
        "standard"
    }

    fn supported_extensions(&self) -> &[&'static str] {
        &["jpg", "jpeg", "png", "tif", "tiff", "webp", "bmp"]
    }

    async fn write(
        &self,
        path: &Path,
        image: &SharedImage,
        _meta: &MetaDataBag,
        params: &Value,
    ) -> IoResult<()> {
        use image::ImageFormat;
        use std::fs::File;
        use std::io::BufWriter;

        let start = std::time::Instant::now();
        tracing::info!(code = "encode_start", path = %path.display(), "encode started");

        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("png")
            .to_lowercase();
        let fmt = match ext.as_str() {
            "jpg" | "jpeg" => ImageFormat::Jpeg,
            "png" => ImageFormat::Png,
            "tif" | "tiff" => ImageFormat::Tiff,
            "webp" => ImageFormat::WebP,
            "bmp" => ImageFormat::Bmp,
            _ => {
                tracing::error!(code = "encode_error", error = %ext, "encode failed");
                return Err(IoError::Unsupported { format: ext });
            }
        };

        let rgba = StdImageWriter::f32_to_rgba8(image);

        // --- 读取编码参数 ---
        let quality = params.get("quality").and_then(|v| v.as_i64()).unwrap_or(92) as u8;
        let _progressive = params
            .get("progressive")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        // JPEG: 通过编码器直接写入（支持 quality 参数）。
        // image 0.25 的 JpegEncoder 不接受 Rgba8（仅 Rgb8），JPEG 本无 alpha，
        // 先丢弃 A 通道再编码。
        if fmt == ImageFormat::Jpeg {
            let rgb: Vec<u8> = rgba
                .chunks_exact(4)
                .flat_map(|p| p[..3].iter().copied())
                .collect();
            let file = File::create(path).map_err(|e| {
                tracing::error!(code = "encode_error", error = %e, "encode failed");
                let os_error = e.raw_os_error();
                IoError::Io {
                    message: e.to_string(),
                    kind: format!("{:?}", e.kind()),
                    os_error,
                }
            })?;
            let writer = BufWriter::new(file);
            let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(writer, quality);
            encoder
                .encode(
                    &rgb,
                    image.width(),
                    image.height(),
                    image::ExtendedColorType::Rgb8,
                )
                .map_err(|e| {
                    tracing::error!(code = "encode_error", error = %e, "encode failed");
                    IoError::Encode {
                        format: "standard",
                        reason: e.to_string(),
                    }
                })?;
            let duration_ms = start.elapsed().as_millis() as u64;
            let bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            tracing::info!(
                code = "encode_done",
                library = "image",
                format = ext,
                bytes = bytes,
                duration_ms = duration_ms,
                "encoded in {duration_ms}ms",
            );
            return Ok(());
        }

        // 其余格式：通过 DynamicImage 统一路径保存
        let Some(rgba_img) = image::RgbaImage::from_raw(image.width(), image.height(), rgba) else {
            tracing::error!(
                code = "encode_error",
                error = "out of memory allocating RGBA buffer",
                "encode failed",
            );
            return Err(IoError::Memory);
        };
        image::DynamicImage::ImageRgba8(rgba_img)
            .save_with_format(path, fmt)
            .map_err(|e| {
                tracing::error!(code = "encode_error", error = %e, "encode failed");
                IoError::Encode {
                    format: "standard",
                    reason: e.to_string(),
                }
            })?;

        let duration_ms = start.elapsed().as_millis() as u64;
        let bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        tracing::info!(
            code = "encode_done",
            library = "image",
            format = ext,
            bytes = bytes,
            duration_ms = duration_ms,
            "encoded in {duration_ms}ms",
        );

        Ok(())
    }
}

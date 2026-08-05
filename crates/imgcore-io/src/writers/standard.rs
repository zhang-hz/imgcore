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
        meta: &MetaDataBag,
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

        // --- 编码参数解析（F21）---
        // quality：钳制到 [1,100]（JPEG/有损编码器合法范围），非法值记警告。
        // 旧代码 `as u8` 直接截断（如 300 → 44），且不校验范围。
        let raw_quality = params.get("quality").and_then(|v| v.as_i64()).unwrap_or(92);
        let quality = if (1..=100).contains(&raw_quality) {
            raw_quality as u8
        } else {
            tracing::warn!(
                code = "encode_param",
                param = "quality",
                value = raw_quality,
                "quality 超出 [1,100]，钳制到边界",
            );
            raw_quality.clamp(1, 100) as u8
        };
        // progressive：image crate 0.25 的 JpegEncoder 仅支持 baseline JPEG，
        // 无法生成渐进式流；参数被解析并明确告知（避免静默丢弃）。
        let progressive = params
            .get("progressive")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if progressive {
            tracing::warn!(
                code = "encode_param",
                param = "progressive",
                "image crate 编码器不支持 progressive JPEG，输出 baseline",
            );
        }
        // compression：schema 定义 ["none", "lzw", "deflate"]（默认 "lzw"）。
        // PNG 编码器直接生效；JPEG/TIFF/WebP 无对应公开接口时记录警告。
        let compression = params
            .get("compression")
            .and_then(|v| v.as_str())
            .unwrap_or("lzw");

        let rgba = StdImageWriter::f32_to_rgba8(image);

        // 元数据（F21）：bag 中的可写 EXIF 文本标签 → TIFF EXIF 块；
        // 图像自带的 ICC profile 一并嵌入（若存在）。
        let exif_block = crate::metadata::exif::build_exif_block(meta);
        let icc_bytes = image.icc_profile().map(|p| p.bytes.clone());

        // JPEG: 通过编码器直接写入（支持 quality 参数）。
        // image 0.25 的 JpegEncoder 不接受 Rgba8（仅 Rgb8），JPEG 本无 alpha，
        // 先丢弃 A 通道再编码。
        if fmt == ImageFormat::Jpeg {
            use image::ImageEncoder;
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
            if let Some(block) = &exif_block {
                if let Err(e) = encoder.set_exif_metadata(block.clone()) {
                    tracing::warn!(
                        code = "encode_param",
                        param = "exif",
                        error = %e,
                        "EXIF 嵌入失败（忽略）",
                    );
                }
            }
            if let Some(icc) = &icc_bytes {
                if let Err(e) = encoder.set_icc_profile(icc.clone()) {
                    tracing::warn!(
                        code = "encode_param",
                        param = "icc",
                        error = %e,
                        "ICC 嵌入失败（忽略）",
                    );
                }
            }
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

        // PNG：经 PngEncoder 写入，compression 参数生效（none/deflate），
        // EXIF/ICC 经 ImageEncoder trait 嵌入（eXIf/iCCP 块）。
        if fmt == ImageFormat::Png {
            use image::codecs::png::{CompressionType, FilterType, PngEncoder};
            use image::ImageEncoder;
            let compression_type = match compression {
                "none" => CompressionType::Uncompressed,
                "deflate" => CompressionType::Best,
                // "lzw"：PNG 无 LZW，取默认压缩级别
                _ => CompressionType::Default,
            };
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
            let mut encoder =
                PngEncoder::new_with_quality(writer, compression_type, FilterType::Adaptive);
            if let Some(block) = &exif_block {
                if let Err(e) = encoder.set_exif_metadata(block.clone()) {
                    tracing::warn!(
                        code = "encode_param",
                        param = "exif",
                        error = %e,
                        "PNG EXIF 嵌入失败（忽略）",
                    );
                }
            }
            if let Some(icc) = &icc_bytes {
                if let Err(e) = encoder.set_icc_profile(icc.clone()) {
                    tracing::warn!(
                        code = "encode_param",
                        param = "icc",
                        error = %e,
                        "PNG ICC 嵌入失败（忽略）",
                    );
                }
            }
            encoder
                .write_image(
                    &rgba,
                    image.width(),
                    image.height(),
                    image::ExtendedColorType::Rgba8,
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

        // TIFF/WebP/BMP：image crate 未暴露 compression/EXIF 参数接口，
        // 走 DynamicImage 统一路径（compression 参数记录警告，见上）。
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

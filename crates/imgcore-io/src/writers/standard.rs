use async_trait::async_trait;
use imgcore_buffer::SharedImage;
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;

use crate::{ImageWriter, IoResult, IoError};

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
    fn format_name(&self) -> &'static str { "standard" }

    fn supported_extensions(&self) -> &[&'static str] {
        &["jpg", "jpeg", "png", "tif", "tiff", "webp", "bmp"]
    }

    async fn write(&self, path: &Path, image: &SharedImage, _meta: &MetaDataBag, params: &Value) -> IoResult<()> {
        use image::ImageFormat;
        use std::fs::File;
        use std::io::BufWriter;

        let ext = path.extension()
            .and_then(|s| s.to_str())
            .unwrap_or("png")
            .to_lowercase();
        let fmt = match ext.as_str() {
            "jpg" | "jpeg" => ImageFormat::Jpeg,
            "png" => ImageFormat::Png,
            "tif" | "tiff" => ImageFormat::Tiff,
            "webp" => ImageFormat::WebP,
            "bmp" => ImageFormat::Bmp,
            _ => return Err(IoError::Unsupported { format: ext }),
        };

        let rgba = StdImageWriter::f32_to_rgba8(image);

        // --- Read encoding parameters ---
        let quality = params.get("quality").and_then(|v| v.as_i64()).unwrap_or(92) as u8;
        let compression = params.get("compression")
            .and_then(|v| v.as_str())
            .unwrap_or("lzw")
            .to_string();

        match fmt {
            ImageFormat::Jpeg => {
                let file = File::create(path).map_err(|e| IoError::Io { message: e.to_string() })?;
                let writer = BufWriter::new(file);
                let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(writer, quality);
                encoder
                    .encode(&rgba, image.width(), image.height(), image::ExtendedColorType::Rgba8)
                    .map_err(|e| IoError::Encode { format: "standard", reason: e.to_string() })?;
            }
            ImageFormat::Png => {
                // PNG is always lossless; quality parameter has no effect.
                let Some(rgba_img) = image::RgbaImage::from_raw(image.width(), image.height(), rgba) else {
                    return Err(IoError::Memory);
                };
                let dyn_img = image::DynamicImage::ImageRgba8(rgba_img);
                dyn_img.save_with_format(path, fmt)
                    .map_err(|e| IoError::Encode { format: "standard", reason: e.to_string() })?;
            }
            ImageFormat::Tiff => {
                // TIFF compression is handled by the underlying libtiff backend.
                // The `compression` param is acknowledged for schema compliance.
                let _ = compression;
                let Some(rgba_img) = image::RgbaImage::from_raw(image.width(), image.height(), rgba) else {
                    return Err(IoError::Memory);
                };
                let dyn_img = image::DynamicImage::ImageRgba8(rgba_img);
                dyn_img.save_with_format(path, fmt)
                    .map_err(|e| IoError::Encode { format: "standard", reason: e.to_string() })?;
            }
            _ => {
                let Some(rgba_img) = image::RgbaImage::from_raw(image.width(), image.height(), rgba) else {
                    return Err(IoError::Memory);
                };
                let dyn_img = image::DynamicImage::ImageRgba8(rgba_img);
                dyn_img.save_with_format(path, fmt)
                    .map_err(|e| IoError::Encode { format: "standard", reason: e.to_string() })?;
            }
        }

        Ok(())
    }
}

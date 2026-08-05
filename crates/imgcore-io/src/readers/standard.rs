use async_trait::async_trait;
use imgcore_buffer::{ColorSpaceTag, ImageF32, Orientation, SharedImage};
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;

use crate::{ImageReader, IoError, IoResult};

/// 将 imgcore_buffer::Orientation 映射为 image crate 的 EXIF 方向（8 向变换）。
fn to_image_orientation(o: Orientation) -> image::metadata::Orientation {
    match o {
        Orientation::Identity => image::metadata::Orientation::NoTransforms,
        Orientation::Rotate90 => image::metadata::Orientation::Rotate90,
        Orientation::Rotate180 => image::metadata::Orientation::Rotate180,
        Orientation::Rotate270 => image::metadata::Orientation::Rotate270,
        Orientation::FlipHorizontal => image::metadata::Orientation::FlipHorizontal,
        Orientation::FlipVertical => image::metadata::Orientation::FlipVertical,
        Orientation::Transpose => image::metadata::Orientation::Rotate90FlipH,
        Orientation::Transverse => image::metadata::Orientation::Rotate270FlipH,
    }
}

/// 基于 `image` crate 的标准图像解码器。
///
/// 支持 JPEG/PNG/TIFF/WebP/BMP 格式。
pub struct StdImageReader;

impl StdImageReader {
    /// 将 `image::DynamicImage` 转换为 32 位浮点 RGBA `ImageF32`。
    fn dynamic_to_f32(img: &image::DynamicImage) -> IoResult<ImageF32> {
        use image::GenericImageView;
        let (w, h) = img.dimensions();
        let rgba = img.to_rgba8();
        let mut f32_img = ImageF32::new(w, h, 4, ColorSpaceTag::Srgb)?;
        for y in 0..h {
            for x in 0..w {
                let p = rgba.get_pixel(x, y);
                let px = f32_img.pixel_mut(x, y);
                px[0] = p[0] as f32 / 255.0;
                px[1] = p[1] as f32 / 255.0;
                px[2] = p[2] as f32 / 255.0;
                px[3] = p[3] as f32 / 255.0;
            }
        }
        Ok(f32_img)
    }
}

#[async_trait]
impl ImageReader for StdImageReader {
    fn format_name(&self) -> &'static str {
        "standard"
    }

    fn can_read(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|s| s.to_str())
            .map(|s| {
                matches!(
                    s.to_lowercase().as_str(),
                    "jpg" | "jpeg" | "png" | "tif" | "tiff" | "webp" | "bmp"
                )
            })
            .unwrap_or(false)
    }

    async fn read(&self, path: &Path, _params: &Value) -> IoResult<(SharedImage, MetaDataBag)> {
        let start = std::time::Instant::now();
        tracing::info!(code = "decode_start", path = %path.display(), "decode started");
        let mut img = image::open(path).map_err(|e| {
            tracing::error!(code = "decode_error", error = %e, "decode failed");
            IoError::Decode {
                format: "standard",
                reason: e.to_string(),
            }
        })?;
        // 审计 F21：读取真实 EXIF 方向并应用——image::open 只解码原始像素，
        // 不自动应用方向；竖拍照片主图解码也需转正。同时把方向写入
        // MetaDataBag 供下游（缩略图生成等）使用。
        let orientation =
            crate::metadata::exif::read_orientation(path).unwrap_or(Orientation::Identity);
        if orientation != Orientation::Identity {
            img.apply_orientation(to_image_orientation(orientation));
        }
        let f32_img = Self::dynamic_to_f32(&img).map_err(|e| {
            tracing::error!(code = "decode_error", error = %e, "decode failed");
            e
        })?;
        let duration_ms = start.elapsed().as_millis() as u64;
        let format = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("standard")
            .to_lowercase();
        tracing::info!(
            code = "decode_done",
            library = "image",
            format = format,
            width = img.width(),
            height = img.height(),
            duration_ms = duration_ms,
            "decoded in {duration_ms}ms",
        );
        let mut meta = MetaDataBag::new();
        meta.orientation = orientation;
        Ok((Arc::new(f32_img), meta))
    }
}

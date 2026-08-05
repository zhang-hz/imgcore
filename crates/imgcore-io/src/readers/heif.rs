use async_trait::async_trait;
use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_meta::MetaDataBag;
use libheif_rs::{ColorSpace, RgbChroma};
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;

use crate::{ImageReader, IoError, IoResult};

/// 用 libheif 解码 HEIF/HEIC/AVIF 文件（共享给 [`HeifReader`] 与
/// `AvifReader`）。
///
/// libheif 本身支持 AVIF（avif brand），解码逻辑完全一致；
/// `format` 仅用于日志与错误信息。
pub(crate) fn decode_heif_file(path: &Path, format: &'static str) -> IoResult<(SharedImage, MetaDataBag)> {
    let ctx = libheif_rs::HeifContext::read_from_file(path.to_str().unwrap_or("")).map_err(|e| {
        tracing::error!(code = "decode_error", error = %e, "decode failed");
        IoError::Decode {
            format,
            reason: format!("heif open: {e}"),
        }
    })?;

    let handle = ctx.primary_image_handle().map_err(|e| {
        tracing::error!(code = "decode_error", error = %e, "decode failed");
        IoError::Decode {
            format,
            reason: format!("heif primary: {e}"),
        }
    })?;

    let libheif = libheif_rs::LibHeif::new();
    let image = libheif
        .decode(&handle, ColorSpace::Rgb(RgbChroma::Rgb), None)
        .map_err(|e| {
            tracing::error!(code = "decode_error", error = %e, "decode failed");
            IoError::Decode {
                format,
                reason: format!("heif decode: {e}"),
            }
        })?;

    let width = image.width();
    let height = image.height();
    let planes = image.planes();

    // 获取 RGB interleaved 数据
    let rgb = planes.interleaved.ok_or_else(|| {
        tracing::error!(
            code = "decode_error",
            error = "decoder returned no interleaved RGB data",
            "decode failed",
        );
        IoError::Decode {
            format,
            reason: "decoder returned no interleaved RGB data".into(),
        }
    })?;
    let stride = rgb.stride;

    let mut f32_img = ImageF32::new(width, height, 4, ColorSpaceTag::LinearRgb).map_err(|e| {
        tracing::error!(code = "decode_error", error = %e, "decode failed");
        e
    })?;

    for y in 0..height {
        for x in 0..width {
            let src_idx = y as usize * stride + x as usize * 3;
            let px = f32_img.pixel_mut(x, y);
            px[0] = rgb.data[src_idx] as f32 / 255.0;
            px[1] = rgb.data[src_idx + 1] as f32 / 255.0;
            px[2] = rgb.data[src_idx + 2] as f32 / 255.0;
            px[3] = 1.0;
        }
    }

    tracing::info!(
        code = "decode_done",
        library = "libheif",
        format = format,
        width = width,
        height = height,
        "decoded in {}ms",
        0,
    );

    Ok((Arc::new(f32_img), MetaDataBag::new()))
}

/// HEIF / HEIC 图像解码器。
///
/// 基于 `libheif-rs` crate 实现，支持读取 `.heic` / `.heif` / `.avif` / `.avifs` 格式文件。
pub struct HeifReader;

#[async_trait]
impl ImageReader for HeifReader {
    fn format_name(&self) -> &'static str {
        "heif"
    }

    fn can_read(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|s| s.to_str())
            .map(|s| matches!(s.to_lowercase().as_str(), "heic" | "heif"))
            .unwrap_or(false)
    }

    async fn read(&self, path: &Path, _params: &Value) -> IoResult<(SharedImage, MetaDataBag)> {
        let start = std::time::Instant::now();
        tracing::info!(code = "decode_start", path = %path.display(), "decode started");
        let result = decode_heif_file(path, "heif");
        let duration_ms = start.elapsed().as_millis() as u64;
        if result.is_ok() {
            let format = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("heif")
                .to_lowercase();
            tracing::info!(
                code = "decode_done",
                library = "libheif",
                format = format,
                duration_ms = duration_ms,
                "decoded in {duration_ms}ms",
            );
        }
        result
    }
}

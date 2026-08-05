use async_trait::async_trait;
use imgcore_buffer::SharedImage;
use imgcore_meta::MetaDataBag;
use libheif_rs::{Channel, ColorSpace, CompressionFormat, EncoderQuality, EncodingOptions, HeifContext, Image, LibHeif, RgbChroma};
use serde_json::Value;
use std::path::Path;

use crate::{ImageWriter, IoError, IoResult};

/// HEIF / HEIC 图像编码器。
///
/// F21 修复：基于 `libheif-rs` 的 HEVC 编码器实现——旧实现为恒失败存根。
/// 参数：`quality`（0-100，默认 90）。EXIF 元数据经
/// `HeifContext::add_exif_metadata` 嵌入（若 bag 含可写标签）。
pub struct HeifWriter;

#[async_trait]
impl ImageWriter for HeifWriter {
    fn format_name(&self) -> &'static str {
        "heif"
    }
    fn supported_extensions(&self) -> &[&'static str] {
        &["heic", "heif"]
    }
    async fn write(
        &self,
        path: &Path,
        image: &SharedImage,
        meta: &MetaDataBag,
        params: &Value,
    ) -> IoResult<()> {
        let start = std::time::Instant::now();
        tracing::info!(code = "encode_start", path = %path.display(), "encode started");

        let width = image.width();
        let height = image.height();

        let raw_quality = params.get("quality").and_then(|v| v.as_i64()).unwrap_or(90);
        let quality = raw_quality.clamp(1, 100) as u8;

        // 构造 RGB interleaved 图像并填入像素
        let mut heif_image = Image::new(width, height, ColorSpace::Rgb(RgbChroma::Rgb)).map_err(
            |e| {
                tracing::error!(code = "encode_error", error = %e, "encode failed");
                IoError::Encode {
                    format: "heif",
                    reason: format!("heif image create: {e}"),
                }
            },
        )?;
        heif_image
            .create_plane(Channel::Interleaved, width, height, 8)
            .map_err(|e| {
                tracing::error!(code = "encode_error", error = %e, "encode failed");
                IoError::Encode {
                    format: "heif",
                    reason: format!("heif plane create: {e}"),
                }
            })?;
        {
            let planes = heif_image.planes_mut();
            let inter = planes.interleaved.ok_or_else(|| {
                tracing::error!(
                    code = "encode_error",
                    error = "no interleaved plane available",
                    "encode failed",
                );
                IoError::Encode {
                    format: "heif",
                    reason: "no interleaved plane available".into(),
                }
            })?;
            for y in 0..height {
                for x in 0..width {
                    let p = image.pixel(x, y);
                    let out = y as usize * inter.stride + x as usize * 3;
                    inter.data[out] = (p.first().copied().unwrap_or(0.0).clamp(0.0, 1.0) * 255.0) as u8;
                    inter.data[out + 1] =
                        (p.get(1).copied().unwrap_or(0.0).clamp(0.0, 1.0) * 255.0) as u8;
                    inter.data[out + 2] =
                        (p.get(2).copied().unwrap_or(0.0).clamp(0.0, 1.0) * 255.0) as u8;
                }
            }
        }

        let mut ctx = HeifContext::new().map_err(|e| {
            tracing::error!(code = "encode_error", error = %e, "encode failed");
            IoError::Encode {
                format: "heif",
                reason: format!("heif context: {e}"),
            }
        })?;
        let libheif = LibHeif::new();
        // 优先 HEVC（.heic 常规编码）；部分发行版 libheif 未编译 x265 插件，
        // 回退 AV1（aom，HEIF 规范支持的压缩格式）。
        let mut encoder = match libheif.encoder_for_format(CompressionFormat::Hevc) {
            Ok(e) => e,
            Err(hevc_err) => libheif
                .encoder_for_format(CompressionFormat::Av1)
                .map_err(|e| {
                    tracing::error!(code = "encode_error", error = %e, "encode failed");
                    IoError::Encode {
                        format: "heif",
                        reason: format!("heif 编码器不可用 (HEVC: {hevc_err}, AV1: {e})"),
                    }
                })?,
        };
        encoder.set_quality(EncoderQuality::Lossy(quality)).map_err(|e| {
            tracing::error!(code = "encode_error", error = %e, "encode failed");
            IoError::Encode {
                format: "heif",
                reason: format!("heif quality: {e}"),
            }
        })?;

        let mut handle = ctx
            .encode_image(
                &heif_image,
                &mut encoder,
                Some(EncodingOptions::new().map_err(|e| {
                    tracing::error!(code = "encode_error", error = %e, "encode failed");
                    IoError::Encode {
                        format: "heif",
                        reason: format!("heif options: {e}"),
                    }
                })?),
            )
            .map_err(|e| {
                tracing::error!(code = "encode_error", error = %e, "encode failed");
                IoError::Encode {
                    format: "heif",
                    reason: format!("heif encode: {e}"),
                }
            })?;

        // F21：EXIF 嵌入（bag 有可写标签时）
        if let Some(exif_block) = crate::metadata::exif::build_exif_block(meta) {
            if let Err(e) = ctx.add_exif_metadata(&mut handle, &exif_block) {
                tracing::warn!(
                    code = "encode_param",
                    param = "exif",
                    error = %e,
                    "HEIF EXIF 嵌入失败（忽略）",
                );
            }
        }

        ctx.write_to_file(path.to_str().unwrap_or("")).map_err(|e| {
            tracing::error!(code = "encode_error", error = %e, "encode failed");
            IoError::Encode {
                format: "heif",
                reason: format!("heif write: {e}"),
            }
        })?;

        let duration_ms = start.elapsed().as_millis() as u64;
        let bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        tracing::info!(
            code = "encode_done",
            library = "libheif",
            format = "heif",
            bytes = bytes,
            duration_ms = duration_ms,
            "encoded in {duration_ms}ms",
        );
        Ok(())
    }
}

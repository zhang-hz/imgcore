use async_trait::async_trait;
use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;

use crate::{ImageReader, IoError, IoResult};

/// LibRaw-based RAW image decoder.
///
/// Supports DNG, CR2, CR3, NEF, NRW, ARW, RAF, ORF, RW2, PEF, SRW, X3F,
/// 3FR, FFF, MEF, MOS, and IIQ formats.
pub struct LibRawReader;

#[async_trait]
impl ImageReader for LibRawReader {
    fn format_name(&self) -> &'static str {
        "raw"
    }

    fn can_read(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|s| s.to_str())
            .map(|s| {
                matches!(
                    s.to_lowercase().as_str(),
                    "dng"
                        | "cr2"
                        | "cr3"
                        | "nef"
                        | "nrw"
                        | "arw"
                        | "raf"
                        | "orf"
                        | "rw2"
                        | "pef"
                        | "srw"
                        | "x3f"
                        | "3fr"
                        | "fff"
                        | "mef"
                        | "mos"
                        | "iiq"
                )
            })
            .unwrap_or(false)
    }

    async fn read(&self, path: &Path, _params: &Value) -> IoResult<(SharedImage, MetaDataBag)> {
        let start = std::time::Instant::now();
        tracing::info!(code = "decode_start", path = %path.display(), "decode started");
        let buf = tokio::fs::read(path).await.map_err(|e| {
            tracing::error!(code = "decode_error", error = %e, "decode failed");
            match e.kind() {
                std::io::ErrorKind::NotFound => IoError::NotFound {
                    path: path.to_string_lossy().to_string(),
                },
                _ => {
                    let os_error = e.raw_os_error();
                    IoError::Io {
                        message: e.to_string(),
                        kind: format!("{:?}", e.kind()),
                        os_error,
                    }
                }
            }
        })?;

        let processed = libraw::Processor::new().process_16bit(&buf).map_err(|e| {
            tracing::error!(code = "decode_error", error = %e, "decode failed");
            IoError::Decode {
                format: "raw",
                reason: format!("process: {e}"),
            }
        })?;

        let width = processed.width();
        let height = processed.height();
        let total_pixels = width * height;
        let total_components = processed.len() as u32;
        let colors = total_components.checked_div(total_pixels).unwrap_or(3);

        let mut f32_img =
            ImageF32::new(width, height, 4, ColorSpaceTag::LinearRgb).map_err(|e| {
                tracing::error!(code = "decode_error", error = %e, "decode failed");
                IoError::Decode {
                    format: "raw",
                    reason: e.to_string(),
                }
            })?;

        // ProcessedImage<u16> derefs to [u16] — tightly packed pixel data.
        for y in 0..height {
            for x in 0..width {
                let idx = (y * width + x) as usize * colors as usize;
                let px = f32_img.pixel_mut(x, y);
                if colors >= 3 {
                    px[0] = processed[idx] as f32 / 65535.0;
                    px[1] = processed[idx + 1] as f32 / 65535.0;
                    px[2] = processed[idx + 2] as f32 / 65535.0;
                } else {
                    let val = processed[idx] as f32 / 65535.0;
                    px[0] = val;
                    px[1] = val;
                    px[2] = val;
                }
                px[3] = 1.0;
            }
        }

        let mut meta = MetaDataBag::new();

        // Try to extract EXIF metadata from the raw file data
        #[cfg(feature = "meta")]
        {
            use exif::Reader;
            use std::io::Cursor;
            let mut cursor = Cursor::new(&buf);
            if let Ok(exif) = Reader::new().read_from_container(&mut cursor) {
                for field in exif.fields() {
                    let name = field.tag.to_string();
                    let value = field.display_value().to_string();
                    meta.exif
                        .tags
                        .insert(name, imgcore_meta::ExifValue::Text(value));
                }
                // 审计 F21：把真实 EXIF 方向写入 MetaDataBag（缩略图生成等
                // 下游据此转正）。这里只填充不应用——LibRaw 处理管线是否已
                // 应用方向不确定，避免双重旋转。
                if let Some(v) = exif
                    .get_field(exif::Tag::Orientation, exif::In::PRIMARY)
                    .and_then(|f| f.value.get_uint(0))
                {
                    meta.orientation = match v {
                        2 => imgcore_buffer::Orientation::FlipHorizontal,
                        3 => imgcore_buffer::Orientation::Rotate180,
                        4 => imgcore_buffer::Orientation::FlipVertical,
                        5 => imgcore_buffer::Orientation::Transpose,
                        6 => imgcore_buffer::Orientation::Rotate90,
                        7 => imgcore_buffer::Orientation::Transverse,
                        8 => imgcore_buffer::Orientation::Rotate270,
                        _ => imgcore_buffer::Orientation::Identity,
                    };
                }
            }
        }

        let duration_ms = start.elapsed().as_millis() as u64;
        let format = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("raw")
            .to_lowercase();
        tracing::info!(
            code = "decode_done",
            library = "libraw",
            format = format,
            width = width,
            height = height,
            duration_ms = duration_ms,
            "decoded in {duration_ms}ms",
        );

        Ok((Arc::new(f32_img), meta))
    }
}

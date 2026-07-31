use async_trait::async_trait;
use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;

use crate::{ImageReader, IoError, IoResult};

/// JPEG-XL 图像解码器。
///
/// 基于 `jpegxl-rs` crate 实现，支持读取 `.jxl` 格式文件。
pub struct JpegXlReader;

#[async_trait]
impl ImageReader for JpegXlReader {
    fn format_name(&self) -> &'static str {
        "jxl"
    }

    fn can_read(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_lowercase() == "jxl")
            .unwrap_or(false)
    }

    async fn read(&self, path: &Path, _params: &Value) -> IoResult<(SharedImage, MetaDataBag)> {
        let start = std::time::Instant::now();
        tracing::info!(code = "decode_start", path = %path.display(), "decode started");
        let data = tokio::fs::read(path).await.map_err(|e| {
            tracing::error!(code = "decode_error", error = %e, "decode failed");
            e
        })?;

        let decoder = jpegxl_rs::decode::JxlDecoder::builder()
            .build()
            .map_err(|e| {
                tracing::error!(code = "decode_error", error = %e, "decode failed");
                IoError::Decode {
                    format: "jxl",
                    reason: e.to_string(),
                }
            })?;

        let (metadata, pixels) = decoder.decode(&data).map_err(|e| {
            tracing::error!(code = "decode_error", error = %e, "decode failed");
            IoError::Decode {
                format: "jxl",
                reason: e.to_string(),
            }
        })?;

        let width = metadata.width;
        let height = metadata.height;
        let num_color = metadata.num_color_channels; // 1 for grayscale, 3 for RGB
        let has_alpha = metadata.has_alpha_channel;
        let src_channels = (num_color + has_alpha as u32) as usize;

        let mut f32_img =
            ImageF32::new(width, height, 4, ColorSpaceTag::LinearRgb).map_err(|e| {
                tracing::error!(code = "decode_error", error = %e, "decode failed");
                e
            })?;

        // Helper closures for safe pixel value access
        let get_u8 = |data: &[u8], idx: usize| -> u8 { *data.get(idx).unwrap_or(&0) };
        let get_u16 = |data: &[u16], idx: usize| -> u16 { *data.get(idx).unwrap_or(&0) };
        let get_f32 = |data: &[f32], idx: usize| -> f32 { data.get(idx).copied().unwrap_or(0.0) };

        match pixels {
            jpegxl_rs::decode::Pixels::Float(pixels) => {
                for y in 0..height {
                    for x in 0..width {
                        let idx = (y * width + x) as usize * src_channels;
                        let px = f32_img.pixel_mut(x, y);
                        let r = if num_color >= 1 {
                            get_f32(&pixels, idx)
                        } else {
                            0.0
                        };
                        let g = if num_color >= 2 {
                            get_f32(&pixels, idx + 1)
                        } else {
                            r
                        };
                        let b = if num_color >= 3 {
                            get_f32(&pixels, idx + 2)
                        } else {
                            r
                        };
                        let a = if has_alpha {
                            let alpha_idx = idx
                                + if num_color >= 3 {
                                    3
                                } else {
                                    num_color as usize
                                };
                            get_f32(&pixels, alpha_idx)
                        } else {
                            1.0
                        };
                        px[0] = r;
                        px[1] = g;
                        px[2] = b;
                        px[3] = a;
                    }
                }
            }
            jpegxl_rs::decode::Pixels::Uint8(pixels) => {
                for y in 0..height {
                    for x in 0..width {
                        let idx = (y * width + x) as usize * src_channels;
                        let px = f32_img.pixel_mut(x, y);
                        let r = get_u8(&pixels, idx) as f32 / 255.0;
                        let g = if num_color >= 2 {
                            get_u8(&pixels, idx + 1) as f32 / 255.0
                        } else {
                            r
                        };
                        let b = if num_color >= 3 {
                            get_u8(&pixels, idx + 2) as f32 / 255.0
                        } else {
                            r
                        };
                        let a = if has_alpha {
                            let alpha_idx = idx
                                + if num_color >= 3 {
                                    3
                                } else {
                                    num_color as usize
                                };
                            get_u8(&pixels, alpha_idx) as f32 / 255.0
                        } else {
                            1.0
                        };
                        px[0] = r;
                        px[1] = g;
                        px[2] = b;
                        px[3] = a;
                    }
                }
            }
            jpegxl_rs::decode::Pixels::Uint16(pixels) => {
                for y in 0..height {
                    for x in 0..width {
                        let idx = (y * width + x) as usize * src_channels;
                        let px = f32_img.pixel_mut(x, y);
                        let r = get_u16(&pixels, idx) as f32 / 65535.0;
                        let g = if num_color >= 2 {
                            get_u16(&pixels, idx + 1) as f32 / 65535.0
                        } else {
                            r
                        };
                        let b = if num_color >= 3 {
                            get_u16(&pixels, idx + 2) as f32 / 65535.0
                        } else {
                            r
                        };
                        let a = if has_alpha {
                            let alpha_idx = idx
                                + if num_color >= 3 {
                                    3
                                } else {
                                    num_color as usize
                                };
                            get_u16(&pixels, alpha_idx) as f32 / 65535.0
                        } else {
                            1.0
                        };
                        px[0] = r;
                        px[1] = g;
                        px[2] = b;
                        px[3] = a;
                    }
                }
            }
            jpegxl_rs::decode::Pixels::Float16(pixels) => {
                for y in 0..height {
                    for x in 0..width {
                        let idx = (y * width + x) as usize * src_channels;
                        let px = f32_img.pixel_mut(x, y);
                        let r = pixels.get(idx).map(|p| p.to_f32()).unwrap_or(0.0);
                        let g = if num_color >= 2 {
                            pixels.get(idx + 1).map(|p| p.to_f32()).unwrap_or(0.0)
                        } else {
                            r
                        };
                        let b = if num_color >= 3 {
                            pixels.get(idx + 2).map(|p| p.to_f32()).unwrap_or(0.0)
                        } else {
                            r
                        };
                        let a = if has_alpha {
                            let alpha_idx = idx
                                + if num_color >= 3 {
                                    3
                                } else {
                                    num_color as usize
                                };
                            pixels.get(alpha_idx).map(|p| p.to_f32()).unwrap_or(1.0)
                        } else {
                            1.0
                        };
                        px[0] = r;
                        px[1] = g;
                        px[2] = b;
                        px[3] = a;
                    }
                }
            }
        }

        let duration_ms = start.elapsed().as_millis() as u64;
        tracing::info!(
            code = "decode_done",
            library = "jpegxl",
            format = "jxl",
            width = width,
            height = height,
            duration_ms = duration_ms,
            "decoded in {duration_ms}ms",
        );

        Ok((Arc::new(f32_img), MetaDataBag::new()))
    }
}

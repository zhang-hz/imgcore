use async_trait::async_trait;
use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;

use crate::{ImageReader, IoResult, IoError};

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
        let data = tokio::fs::read(path).await?;

        let decoder = jpegxl_rs::decode::JxlDecoder::builder()
            .build()
            .map_err(|e| IoError::Decode {
                format: "jxl",
                reason: e.to_string(),
            })?;

        let (metadata, pixels) = decoder.decode(&data).map_err(|e| IoError::Decode {
            format: "jxl",
            reason: e.to_string(),
        })?;

        let width = metadata.width;
        let height = metadata.height;
        let has_alpha = metadata.has_alpha_channel;
        let channels: u8 = if has_alpha { 4 } else { 3 };

        let mut f32_img = ImageF32::new(width, height, 4, ColorSpaceTag::LinearRgb)?;

        match pixels {
            jpegxl_rs::decode::Pixels::Float(pixels) => {
                for y in 0..height {
                    for x in 0..width {
                        let idx = (y * width + x) as usize * channels as usize;
                        let px = f32_img.pixel_mut(x, y);
                        px[0] = pixels.get(idx).copied().unwrap_or(0.0);
                        px[1] = pixels.get(idx + 1).copied().unwrap_or(0.0);
                        px[2] = pixels.get(idx + 2).copied().unwrap_or(0.0);
                        px[3] = if has_alpha {
                            pixels.get(idx + 3).copied().unwrap_or(1.0)
                        } else {
                            1.0
                        };
                    }
                }
            }
            jpegxl_rs::decode::Pixels::Uint8(pixels) => {
                for y in 0..height {
                    for x in 0..width {
                        let idx = (y * width + x) as usize * channels as usize;
                        let px = f32_img.pixel_mut(x, y);
                        px[0] = pixels[idx] as f32 / 255.0;
                        px[1] = pixels[idx + 1] as f32 / 255.0;
                        px[2] = pixels[idx + 2] as f32 / 255.0;
                        px[3] = if has_alpha {
                            pixels[idx + 3] as f32 / 255.0
                        } else {
                            1.0
                        };
                    }
                }
            }
            jpegxl_rs::decode::Pixels::Uint16(pixels) => {
                for y in 0..height {
                    for x in 0..width {
                        let idx = (y * width + x) as usize * channels as usize;
                        let px = f32_img.pixel_mut(x, y);
                        px[0] = pixels[idx] as f32 / 65535.0;
                        px[1] = pixels[idx + 1] as f32 / 65535.0;
                        px[2] = pixels[idx + 2] as f32 / 65535.0;
                        px[3] = if has_alpha {
                            pixels[idx + 3] as f32 / 65535.0
                        } else {
                            1.0
                        };
                    }
                }
            }
            jpegxl_rs::decode::Pixels::Float16(pixels) => {
                for y in 0..height {
                    for x in 0..width {
                        let idx = (y * width + x) as usize * channels as usize;
                        let px = f32_img.pixel_mut(x, y);
                        px[0] = pixels.get(idx).map(|p| p.to_f32()).unwrap_or(0.0);
                        px[1] = pixels.get(idx + 1).map(|p| p.to_f32()).unwrap_or(0.0);
                        px[2] = pixels.get(idx + 2).map(|p| p.to_f32()).unwrap_or(0.0);
                        px[3] = if has_alpha {
                            pixels.get(idx + 3).map(|p| p.to_f32()).unwrap_or(1.0)
                        } else {
                            1.0
                        };
                    }
                }
            }
        }

        Ok((Arc::new(f32_img), MetaDataBag::new()))
    }
}

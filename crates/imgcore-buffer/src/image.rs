use crate::aligned::AlignedVec;
use crate::color_space::ColorSpaceTag;
use crate::errors::{ImageError, ImageResult};
use crate::icc::IccProfile;
use crate::orientation::{Orientation, PremultipliedAlpha};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

const ROW_ALIGNMENT_BYTES: usize = 64;
const PIXEL_BYTES: usize = 16; // RGBA f32 = 16 bytes per pixel

/// 全局单调递增的 image_id。
static IMAGE_ID_GEN: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ImageId(pub u64);

impl ImageId {
    pub fn fresh() -> Self { Self(IMAGE_ID_GEN.fetch_add(1, Ordering::Relaxed)) }
}

#[derive(Debug, Clone)]
pub struct ImageF32 {
    width: u32,
    height: u32,
    stride_pixels: u32, // pixels per row(含行 padding)
    stride_bytes: u32,  // stride_pixels * channels * 4
    channels: u8,
    color_space: ColorSpaceTag,
    icc: Option<IccProfile>,
    orientation: Orientation,
    premultiplied: PremultipliedAlpha,
    image_id: ImageId,
    pixels: AlignedVec<f32>,
}

impl ImageF32 {
    pub fn new(width: u32, height: u32, channels: u8, color_space: ColorSpaceTag) -> ImageResult<Self> {
        Self::with_color_space_and_icc(width, height, channels, color_space, None)
    }

    pub fn with_color_space_and_icc(
        width: u32, height: u32, channels: u8,
        color_space: ColorSpaceTag, icc: Option<IccProfile>,
    ) -> ImageResult<Self> {
        if width == 0 || height == 0 {
            return Err(ImageError::ZeroDimension);
        }
        if !matches!(channels, 1 | 3 | 4) {
            return Err(ImageError::ColorspaceError(format!(
                "channels must be 1, 3, or 4, got {channels}")));
        }
        if let Some(icc) = &icc {
            if !icc.is_empty() && icc.tag != color_space && icc.tag != ColorSpaceTag::Custom {
                return Err(ImageError::ColorspaceError(format!(
                    "ICC tag {} 与 image color_space {} 不一致", icc.tag, color_space)));
            }
        }

        let row_data_bytes = (width as usize) * (channels as usize) * PIXEL_BYTES;
        let stride_bytes = row_data_bytes.div_ceil(ROW_ALIGNMENT_BYTES) * ROW_ALIGNMENT_BYTES;
        let stride_pixels = stride_bytes / PIXEL_BYTES;
        let total = stride_pixels * height as usize;

        let pixels = AlignedVec::<f32>::with_capacity_zeroed(total, ROW_ALIGNMENT_BYTES)?;

        Ok(Self {
            width, height, stride_pixels: stride_pixels as u32, stride_bytes: stride_bytes as u32,
            channels, color_space, icc,
            orientation: Orientation::default(),
            premultiplied: PremultipliedAlpha::default(),
            image_id: ImageId::fresh(),
            pixels,
        })
    }

    pub fn from_aligned(
        width: u32, height: u32, channels: u8,
        pixels: AlignedVec<f32>, color_space: ColorSpaceTag,
    ) -> ImageResult<Self> {
        Self::with_color_space_and_icc(width, height, channels, color_space, None)
            .and_then(|mut img| {
                let stride_pixels = img.stride_pixels;
                if pixels.len() != (stride_pixels as usize) * (height as usize) {
                    return Err(ImageError::PixelDataLengthMismatch {
                        actual: pixels.len(),
                        expected: (stride_pixels as usize) * (height as usize),
                    });
                }
                img.pixels = pixels;
                Ok(img)
            })
    }

    // --- Getter ---
    pub fn width(&self) -> u32 { self.width }
    pub fn height(&self) -> u32 { self.height }
    pub fn channels(&self) -> u8 { self.channels }
    pub fn pixel_count(&self) -> usize { (self.width as usize) * (self.height as usize) }
    pub fn stride_pixels(&self) -> u32 { self.stride_pixels }
    pub fn stride_bytes(&self) -> u32 { self.stride_bytes }
    pub fn color_space(&self) -> ColorSpaceTag { self.color_space }
    pub fn icc_profile(&self) -> Option<&IccProfile> { self.icc.as_ref() }
    pub fn orientation(&self) -> Orientation { self.orientation }
    pub fn premultiplied_alpha(&self) -> PremultipliedAlpha { self.premultiplied }
    pub fn image_id(&self) -> ImageId { self.image_id }
    pub fn len(&self) -> usize { self.pixels.len() }
    pub fn is_empty(&self) -> bool { self.pixels.is_empty() }

    // --- Mutator ---
    pub fn set_orientation(&mut self, o: Orientation) { self.orientation = o; }
    pub fn set_premultiplied_alpha(&mut self, p: PremultipliedAlpha) { self.premultiplied = p; }
    pub fn set_icc_profile(&mut self, icc: IccProfile) { self.icc = Some(icc); }

    // --- Pixel access ---
    pub fn as_slice(&self) -> &[f32] { self.pixels.as_slice() }
    pub fn as_slice_mut(&mut self) -> &mut [f32] { self.pixels.as_slice_mut() }

    pub fn pixel(&self, x: u32, y: u32) -> &[f32] {
        let x = x as usize; let y = y as usize;
        let stride = self.stride_pixels as usize;
        let ch = self.channels as usize;
        let start = y * stride + x * ch;
        &self.pixels.as_slice()[start..start + ch]
    }

    pub fn pixel_mut(&mut self, x: u32, y: u32) -> &mut [f32] {
        let x = x as usize; let y = y as usize;
        let stride = self.stride_pixels as usize;
        let ch = self.channels as usize;
        let start = y * stride + x * ch;
        &mut self.pixels.as_slice_mut()[start..start + ch]
    }
}

pub type SharedImage = Arc<ImageF32>;

/// Copy-on-Write:如果 Arc 强引用计数 == 1,复用底层缓冲区;
/// 否则克隆一份新像素数据(深拷贝)。
pub fn cow_clone_for_write(this: &SharedImage) -> SharedImage {
    if Arc::strong_count(this) == 1 {
        Arc::clone(this)
    } else {
        let mut copy = ImageF32::new(this.width, this.height, this.channels, this.color_space)
            .expect("cow_clone_for_write: failed to create image copy");
        copy.as_slice_mut().copy_from_slice(this.as_slice());
        Arc::new(copy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_creates_zeroed() {
        let img = ImageF32::new(10, 5, 4, ColorSpaceTag::LinearRgb).unwrap();
        assert_eq!(img.width(), 10);
        assert_eq!(img.height(), 5);
        assert_eq!(img.channels(), 4);
        assert!(img.as_slice().iter().all(|&x| x == 0.0));
    }
}

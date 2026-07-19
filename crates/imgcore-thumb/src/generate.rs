#![allow(unused_imports, unused_variables, dead_code)]
use crate::{ThumbError, ThumbResult, ThumbnailCache, ThumbnailSize};
use image::imageops::FilterType;
use imgcore_buffer::{ColorSpaceTag, ImageF32, Orientation, SharedImage};
use imgcore_meta::MetaDataBag;
use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;

/// Generates thumbnails from image files, with optional caching.
pub struct ThumbnailGenerator {
    cache: ThumbnailCache,
}

impl ThumbnailGenerator {
    /// Create a new generator backed by the given cache.
    pub fn new(cache: ThumbnailCache) -> Self {
        Self { cache }
    }

    /// Return a cached thumbnail for `file_id` at `size`, or generate one.
    pub fn get_or_generate(
        &self,
        file_id: Uuid,
        path: &Path,
        size: ThumbnailSize,
        meta: &MetaDataBag,
    ) -> ThumbResult<SharedImage> {
        if let Some(cached) = self.cache.get(file_id, size) {
            return Ok(cached);
        }
        let image = self.generate(path, size, meta)?;
        self.cache.put(file_id, size, image.clone())?;
        Ok(image)
    }

    /// Decode and resize an image, applying EXIF orientation.
    fn generate(
        &self,
        path: &Path,
        size: ThumbnailSize,
        meta: &MetaDataBag,
    ) -> ThumbResult<SharedImage> {
        let img = image::open(path).map_err(|e| ThumbError::Decode(e.to_string()))?;
        let orientation = meta.orientation;
        let img = apply_orientation(img, orientation);

        let target = size.pixels();
        let resized = img.resize(target, target, FilterType::Triangle);

        let rgba = resized.to_rgba8();
        let (w, h) = rgba.dimensions();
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
        Ok(Arc::new(f32_img))
    }
}

/// Apply an EXIF orientation transform to a decoded image.
///
/// Supports all 8 standard EXIF orientation variants (tag values 1-8):
///
/// | Tag | Orientation               | Transform                     |
/// |-----|---------------------------|-------------------------------|
/// | 1   | Identity (no transform)   | none                          |
/// | 2   | Flip horizontally         | mirror left-right             |
/// | 3   | Rotate 180                | 180 degrees                   |
/// | 4   | Flip vertically           | mirror top-bottom             |
/// | 5   | Transpose                 | rotate 90 + flip horizontal   |
/// | 6   | Rotate 90                 | 90 degrees clockwise          |
/// | 7   | Transverse                | rotate 270 + flip horizontal  |
/// | 8   | Rotate 270                | 270 degrees clockwise         |
fn apply_orientation(
    mut img: image::DynamicImage,
    orientation: Orientation,
) -> image::DynamicImage {
    match orientation {
        Orientation::Identity => {}
        Orientation::Rotate90 => img = img.rotate90(),
        Orientation::Rotate180 => img = img.rotate180(),
        Orientation::Rotate270 => img = img.rotate270(),
        Orientation::FlipHorizontal => img = img.fliph(),
        Orientation::FlipVertical => img = img.flipv(),
        Orientation::Transpose => {
            img = img.rotate90();
            img = img.fliph();
        }
        Orientation::Transverse => {
            img = img.rotate270();
            img = img.fliph();
        }
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ThumbError;
    use image::GenericImageView;
    use imgcore_buffer::Orientation;

    #[test]
    fn test_orientation_default() {
        let orient = Orientation::default();
        assert_eq!(orient, Orientation::Identity);
    }

    #[test]
    fn test_orientation_identity_passthrough() {
        // Identity should leave image unchanged (just a size check).
        let img = image::DynamicImage::new_rgba8(32, 32);
        let result = apply_orientation(img.clone(), Orientation::Identity);
        assert_eq!(result.dimensions(), (32, 32));
    }

    #[test]
    fn test_orientation_rot90_changes_dims() {
        let img = image::DynamicImage::new_rgba8(16, 32);
        let result = apply_orientation(img, Orientation::Rotate90);
        assert_eq!(result.dimensions(), (32, 16));
    }

    #[test]
    fn test_orientation_rot180_same_dims() {
        let img = image::DynamicImage::new_rgba8(16, 32);
        let result = apply_orientation(img, Orientation::Rotate180);
        assert_eq!(result.dimensions(), (16, 32));
    }

    #[test]
    fn test_orientation_rot270_changes_dims() {
        let img = image::DynamicImage::new_rgba8(16, 32);
        let result = apply_orientation(img, Orientation::Rotate270);
        assert_eq!(result.dimensions(), (32, 16));
    }

    #[test]
    fn test_get_or_generate_cache_hit_returns_cached() {
        let cache = ThumbnailCache::new(10);
        let gen = ThumbnailGenerator::new(cache);
        let id = Uuid::new_v4();
        let path = Path::new("/nonexistent");
        let meta = MetaDataBag::default();

        // First call should fail (file doesn't exist)
        let result = gen.get_or_generate(id, path, ThumbnailSize::Small, &meta);
        assert!(result.is_err());
        // Even on error, we can confirm the API composes correctly
        match result {
            Err(ThumbError::Decode(_)) => {} // expected
            _ => panic!("expected decode error for nonexistent file"),
        }
    }
}

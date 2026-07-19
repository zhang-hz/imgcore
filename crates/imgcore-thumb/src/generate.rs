use crate::ThumbnailSize;
use imgcore_buffer::ImageF32;
use std::sync::Arc;

/// Placeholder for Task 5 — thumbnail generation.
pub struct ThumbnailGenerator;

impl ThumbnailGenerator {
    pub fn generate(
        _image: &ImageF32,
        _size: ThumbnailSize,
    ) -> Result<Arc<ImageF32>, crate::ThumbError> {
        unimplemented!("ThumbnailGenerator will be implemented in SP3 Task 5")
    }
}

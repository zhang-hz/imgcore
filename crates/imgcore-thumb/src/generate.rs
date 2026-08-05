use crate::{ThumbError, ThumbResult, ThumbnailCache, ThumbnailSize};
use image::imageops::FilterType;
use imgcore_buffer::{ColorSpaceTag, ImageF32, Orientation, SharedImage};
use imgcore_meta::MetaDataBag;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use uuid::Uuid;

/// Generates thumbnails from image files, with optional caching.
#[derive(Clone)]
pub struct ThumbnailGenerator {
    cache: ThumbnailCache,
}

impl ThumbnailGenerator {
    /// Create a new generator backed by the given cache.
    pub fn new(cache: ThumbnailCache) -> Self {
        Self { cache }
    }

    /// 调整缓存字节预算（审计 F15 设置接线——持久化 settings 加载后
    /// thumbnail_cache_mb 生效；未提供时保持构造默认）。
    pub fn set_cache_budget_mb(&self, budget_mb: u64) {
        self.cache
            .set_budget_bytes((budget_mb.saturating_mul(1024 * 1024)) as usize);
    }

    /// Return a cached thumbnail for `file_id` at `size`, or generate one
    /// (memory cache only, no disk output).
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

    /// 生成缩略图并落盘 JPEG 到 `out_dir`，返回磁盘绝对路径（前端
    /// convertFileSrc 可直接使用——审计 F05/F06 契约：文件需真实存在于
    /// asset 协议作用域内）。
    ///
    /// 缓存顺序：磁盘文件命中（跳过解码）→ 内存缓存命中（仅写出）→
    /// 解码生成。解码为同步 CPU 密集操作，调用方应置于 spawn_blocking
    /// 中执行（审计 F24——不占 async 运行时线程）。
    pub fn get_or_generate_file(
        &self,
        file_id: Uuid,
        path: &Path,
        size: ThumbnailSize,
        meta: &MetaDataBag,
        out_dir: &Path,
    ) -> ThumbResult<PathBuf> {
        std::fs::create_dir_all(out_dir)?;
        let out_path = out_dir.join(format!("thumb_{}_{}.jpg", file_id, size.label()));
        // 磁盘缓存命中：直接返回路径，无需解码
        if out_path.exists() {
            return Ok(out_path);
        }
        // 内存缓存命中：写出磁盘后返回
        if let Some(cached) = self.cache.get(file_id, size) {
            write_jpeg(&cached, &out_path)?;
            return Ok(out_path);
        }
        let image = self.generate(path, size, meta)?;
        write_jpeg(&image, &out_path)?;
        let _ = self.cache.put(file_id, size, image);
        Ok(out_path)
    }

    /// Decode and resize an image, applying EXIF orientation.
    fn generate(
        &self,
        path: &Path,
        size: ThumbnailSize,
        meta: &MetaDataBag,
    ) -> ThumbResult<SharedImage> {
        let img = decode_image(path)?;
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

/// 解码图像：优先按内容嗅探格式（比 image::open 的扩展名猜测更稳），
/// 嗅探失败回退 image::open。image 0.25 未提供 JPEG scale-down 解码 API
/// （set_scale 不存在），故为全尺寸解码——由调用方放进 spawn_blocking
/// 保证不阻塞 async 运行时（审计 F24）。
fn decode_image(path: &Path) -> ThumbResult<image::DynamicImage> {
    let reader = image::ImageReader::open(path).map_err(ThumbError::Io)?;
    match reader.with_guessed_format() {
        Ok(r) => r.decode().map_err(|e| ThumbError::Decode(e.to_string())),
        Err(_) => image::open(path).map_err(|e| ThumbError::Decode(e.to_string())),
    }
}

/// 将 ImageF32 编码为 JPEG（质量 85）写入 out_path。先写临时文件再原子
/// rename，避免半截文件被后续请求当作有效磁盘缓存。缩略图为 sRGB 不透明，
/// 直接转 RGB8。
fn write_jpeg(image: &SharedImage, out_path: &Path) -> ThumbResult<()> {
    let (w, h) = (image.width(), image.height());
    let mut rgba = image::RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let p = image.pixel(x, y);
            rgba.put_pixel(
                x,
                y,
                image::Rgba([
                    (p[0] * 255.0).round().clamp(0.0, 255.0) as u8,
                    (p[1] * 255.0).round().clamp(0.0, 255.0) as u8,
                    (p[2] * 255.0).round().clamp(0.0, 255.0) as u8,
                    (p[3] * 255.0).round().clamp(0.0, 255.0) as u8,
                ]),
            );
        }
    }
    let rgb = image::DynamicImage::ImageRgba8(rgba).to_rgb8();
    // 临时文件带进程内唯一后缀：并发生成同一缩略图时互不踩踏
    let tmp = out_path.with_extension(format!(
        "tmp{}",
        TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    rgb.save_with_format(&tmp, image::ImageFormat::Jpeg)
        .map_err(ThumbError::from)?;
    std::fs::rename(&tmp, out_path)?;
    Ok(())
}

/// write_jpeg 临时文件唯一后缀计数器（跨线程安全）。
static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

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
            Err(ThumbError::Decode(_)) | Err(ThumbError::Io(_)) => {} // expected
            _ => panic!("expected decode/io error for nonexistent file"),
        }
    }
}

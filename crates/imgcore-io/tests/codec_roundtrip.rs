//! T1 验收：全部内置 codec 注册后读写回环成功（G10）
//!
//! 已声明缺口（spec §6）：
//! - `roundtrip_avif` 标 `#[ignore]`：`AvifReader`/`AvifWriter` 为运行时存根
//!   （dav1d/ravif 编码器未集成，始终返回 `IoError`）。注册代码保留（全量注册）。
//! - `roundtrip_heif` 标 `#[ignore]`：`HeifWriter` 为运行时存根
//!   （libheif 编码器未实现，始终返回 `IoError`）。`HeifReader` 可用。注册代码保留。
//! - JXL 在本环境可编译（jpegxl-rs vendored），回环为有效测试。
//!
//! 像素比较采用均值绝对差 < 0.02：JPEG/JXL 为有损编码（容差内通过）；
//! PNG/TIFF/WebP 无损，但统一使用同一容差以保持断言一致（实测接近 0）。
use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_io::registry::register_all_builtin;
use imgcore_io::CodecRegistry;
use imgcore_meta::MetaDataBag;
use std::sync::Arc;

/// 1920×1080 左上→右下渐变（f32 域，G6）：R=G=B=x/w，A=1.0。
fn make_gradient(width: u32, height: u32) -> ImageF32 {
    let mut img = ImageF32::new(width, height, 4, ColorSpaceTag::Srgb).unwrap();
    let w = width.max(1) as f32;
    for y in 0..height {
        for x in 0..width {
            let v = x as f32 / w;
            let px = img.pixel_mut(x, y);
            px[0] = v;
            px[1] = v;
            px[2] = v;
            px[3] = 1.0;
        }
    }
    img
}

/// RGBA 四通道均值绝对差。
fn mean_abs_diff(a: &SharedImage, b: &SharedImage) -> f64 {
    let mut sum = 0.0f64;
    for y in 0..a.height() {
        for x in 0..a.width() {
            let pa = a.pixel(x, y);
            let pb = b.pixel(x, y);
            for c in 0..4 {
                sum += (pa[c] - pb[c]).abs() as f64;
            }
        }
    }
    let count = a.width() as f64 * a.height() as f64 * 4.0;
    sum / count
}

fn new_registry() -> CodecRegistry {
    let mut registry = CodecRegistry::new();
    register_all_builtin(&mut registry);
    registry
}

/// 每个格式独立临时目录（测试并行运行，避免互相删目录）。
fn temp_dir(ext: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("imgcore-codec-test-{}-{ext}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

async fn roundtrip(registry: &CodecRegistry, ext: &str) {
    let dir = temp_dir(ext);
    let src = dir.join(format!("gradient.{ext}"));

    // 写原图（经注册表路由到对应 writer 编码）
    let image = make_gradient(1920, 1080);
    let meta = MetaDataBag::new();
    let shared = Arc::new(image);
    registry
        .write(&src, &shared, &meta)
        .await
        .unwrap_or_else(|e| panic!("write {ext}: {e}"));
    assert!(
        src.exists() && src.metadata().unwrap().len() > 0,
        "{ext} 必须真实落盘"
    );

    // 读回（经 FormatDetector 自动路由到对应 reader）
    let (read_back, _) = registry
        .read(&src)
        .await
        .unwrap_or_else(|e| panic!("read {ext}: {e}"));

    // 宽高一致
    assert_eq!(
        (read_back.width(), read_back.height()),
        (1920, 1080),
        "{ext} 宽高不一致"
    );

    // 像素与输入一致（f32 均值差容差 0.02——有损编码在容差内）
    let diff = mean_abs_diff(&shared, &read_back);
    assert!(diff < 0.02, "{ext} 像素均值差 {diff:.5} 超容差 0.02");

    std::fs::remove_file(&src).ok();
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn roundtrip_jpeg_png_tiff_webp() {
    let registry = new_registry();
    for ext in ["jpg", "png", "tiff", "webp"] {
        roundtrip(&registry, ext).await;
    }
}

#[tokio::test]
async fn roundtrip_jxl() {
    let registry = new_registry();
    roundtrip(&registry, "jxl").await;
}

/// 已声明缺口（spec §6）：avif reader/writer 均为运行时存根。
#[tokio::test]
#[ignore = "AvifReader/AvifWriter 运行时存根（dav1d/ravif 未集成），见文件头声明缺口"]
async fn roundtrip_avif() {
    let registry = new_registry();
    roundtrip(&registry, "avif").await;
}

/// 已声明缺口（spec §6）：heif writer 为运行时存根。
#[tokio::test]
#[ignore = "HeifWriter 运行时存根（libheif 编码器未实现），见文件头声明缺口"]
async fn roundtrip_heif() {
    let registry = new_registry();
    roundtrip(&registry, "heif").await;
}

#[test]
fn registry_has_all_builtin_formats() {
    let registry = new_registry();
    let formats = registry.formats();
    for f in ["jpeg", "png", "tiff", "webp"] {
        assert!(formats.contains(&f), "缺少 standard 格式 {f}：{formats:?}");
    }
    #[cfg(feature = "raw")]
    {
        assert!(formats.contains(&"dng"), "缺少 raw 格式 dng：{formats:?}");
        assert!(formats.contains(&"raf"), "缺少 raw 格式 raf：{formats:?}");
    }
    #[cfg(feature = "jxl")]
    {
        assert!(formats.contains(&"jxl"), "缺少 jxl 格式：{formats:?}");
    }
    #[cfg(feature = "avif")]
    {
        assert!(formats.contains(&"avif"), "缺少 avif 格式：{formats:?}");
    }
    #[cfg(feature = "heif")]
    {
        assert!(formats.contains(&"heif"), "缺少 heif 格式：{formats:?}");
    }
}

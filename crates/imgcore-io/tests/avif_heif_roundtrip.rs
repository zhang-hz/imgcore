//! F21 回归：AVIF / HEIF 编码器与解码器真实往返（不再是恒失败存根）。
//!
//! - AVIF：AvifWriter（ravif）→ AvifReader（libheif）
//! - HEIF：HeifWriter（libheif HEVC）→ HeifReader（libheif）
//! - 注册表路径：registry.write_with_params → FormatDetector 自动路由读回
use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_io::readers::avif::AvifReader;
use imgcore_io::readers::heif::HeifReader;
use imgcore_io::registry::register_all_builtin;
use imgcore_io::writers::avif::AvifWriter;
use imgcore_io::writers::heif::HeifWriter;
use imgcore_io::{CodecRegistry, ImageReader, ImageWriter};
use imgcore_meta::{ExifValue, MetaDataBag};
use std::path::PathBuf;
use std::sync::Arc;

/// 1920×1080 左上→右下渐变（与 codec_roundtrip 一致的构造）。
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

fn temp_path(ext: &str, tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "imgcore_avifheif_{tag}_{}_{:?}.{ext}",
        std::process::id(),
        std::thread::current().id()
    ))
}

/// AVIF 往返：ravif 编码 → libheif 解码，宽高一致、像素均值差在容差内。
#[tokio::test]
async fn avif_roundtrip_via_writer_and_reader() {
    let img = Arc::new(make_gradient(64, 48));
    let out = temp_path("avif", "rt");
    AvifWriter
        .write(
            &out,
            &img,
            &MetaDataBag::new(),
            &serde_json::json!({"quality": 70, "speed": 6}),
        )
        .await
        .expect("AVIF 编码应成功（ravif）");
    assert!(out.exists() && out.metadata().unwrap().len() > 0, "AVIF 应真实落盘");

    let (img2, _) = AvifReader
        .read(&out, &serde_json::json!({}))
        .await
        .expect("AVIF 解码应成功（libheif）");
    assert_eq!((img2.width(), img2.height()), (64, 48));

    // 渐变有损压缩后均值差应较小
    let mut sum = 0.0f64;
    for y in 0..48 {
        for x in 0..64 {
            let a = img.pixel(x, y);
            let b = img2.pixel(x, y);
            for c in 0..4 {
                sum += (a[c] - b[c]).abs() as f64;
            }
        }
    }
    let diff = sum / (64.0 * 48.0 * 4.0);
    assert!(diff < 0.05, "AVIF 像素均值差 {diff:.5} 过大");

    std::fs::remove_file(&out).ok();
}

/// HEIF 往返：libheif HEVC 编码 → libheif 解码。
#[tokio::test]
async fn heif_roundtrip_via_writer_and_reader() {
    let img = Arc::new(make_gradient(64, 48));
    let out = temp_path("heic", "rt");
    HeifWriter
        .write(
            &out,
            &img,
            &MetaDataBag::new(),
            &serde_json::json!({"quality": 80}),
        )
        .await
        .expect("HEIF 编码应成功（libheif HEVC）");
    assert!(out.exists() && out.metadata().unwrap().len() > 0, "HEIF 应真实落盘");

    let (img2, _) = HeifReader
        .read(&out, &serde_json::json!({}))
        .await
        .expect("HEIF 解码应成功");
    assert_eq!((img2.width(), img2.height()), (64, 48));

    std::fs::remove_file(&out).ok();
}

/// HEIF 编码嵌入 EXIF：写回 Make/Model 标签后读回保留。
#[tokio::test]
async fn heif_embed_exif_roundtrip() {
    let img = Arc::new(make_gradient(32, 32));
    let mut bag = MetaDataBag::new();
    bag.exif.tags.insert("Make".into(), ExifValue::Text("Canon".into()));
    bag.exif
        .tags
        .insert("Model".into(), ExifValue::Text("EOS R5".into()));
    let out = temp_path("heic", "exif");
    HeifWriter
        .write(&out, &img, &bag, &serde_json::json!({"quality": 80}))
        .await
        .expect("HEIF 编码应成功");

    // 经 libheif 读回（HeifReader 返回空 bag；EXIF 用 kamadak 独立读路径验证）
    let exif = imgcore_io::metadata::exif::read_exif(&out).expect("HEIF 应含可解析 EXIF");
    assert_eq!(
        exif.tags.get("Make").map(|v| v.to_string()).as_deref(),
        Some("\"Canon\""),
        "HEIF EXIF Make 往返失败"
    );
    std::fs::remove_file(&out).ok();
}

/// 注册表路径：write_with_params → detect 路由（avif brand → AvifReader）→ 读回。
#[tokio::test]
async fn registry_avif_roundtrip() {
    let mut registry = CodecRegistry::new();
    register_all_builtin(&mut registry);
    let img = Arc::new(make_gradient(32, 32));
    let out = temp_path("avif", "registry");
    registry
        .write_with_params(
            &out,
            &img,
            &MetaDataBag::new(),
            &serde_json::json!({"quality": 60, "speed": 7}),
        )
        .await
        .expect("注册表 AVIF 写入应成功");
    let (img2, _) = registry
        .read(&out)
        .await
        .expect("注册表 AVIF 读回应成功");
    assert_eq!((img2.width(), img2.height()), (32, 32));
    std::fs::remove_file(&out).ok();
}

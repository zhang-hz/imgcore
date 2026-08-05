//! F27 修复：解码 e2e 测试不再因 fixture 缺失静默跳过。
//! 源图测试内生成（image crate / 各 writer），真实解码；RAW 显式标注跳过。
use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_io::readers::standard::StdImageReader;
use imgcore_io::writers::avif::AvifWriter;
use imgcore_io::writers::heif::HeifWriter;
use imgcore_io::writers::jxl::JpegXlWriter;
use imgcore_io::writers::standard::StdImageWriter;
use imgcore_io::{ImageReader, ImageWriter};
use imgcore_meta::MetaDataBag;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn make_source() -> Arc<ImageF32> {
    let mut img = ImageF32::new(16, 12, 4, ColorSpaceTag::Srgb).unwrap();
    for y in 0..12 {
        for x in 0..16 {
            let p = img.pixel_mut(x, y);
            p[0] = x as f32 / 16.0;
            p[1] = y as f32 / 12.0;
            p[2] = 0.4;
            p[3] = 1.0;
        }
    }
    Arc::new(img)
}

fn temp_path(ext: &str, tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "imgcore_e2e_dec_{tag}_{}_{:?}.{ext}",
        std::process::id(),
        std::thread::current().id()
    ))
}

/// DNG 无法程序化生成（LibRaw 需真实相机文件）——显式标注跳过。
#[tokio::test]
async fn test_raw_decode_dng() {
    eprintln!("SKIP: 无法程序化生成 dng 相机 RAW fixture（LibRaw 需真实相机文件），测试跳过");
}

/// JPEG：测试内生成 fixture，真实解码。
#[tokio::test]
async fn test_std_read_jpeg() {
    let reader = StdImageReader;
    let p = temp_path("jpg", "std_jpeg");
    // 生成 fixture：直接编码 source
    let img = make_source();
    StdImageWriter
        .write(&p, &img, &MetaDataBag::new(), &serde_json::json!({"quality": 90}))
        .await
        .expect("JPEG fixture 生成失败");
    let result = reader.read(&p, &serde_json::json!({})).await;
    assert!(result.is_ok(), "StdImageReader should read JPEG");
    let (img, _meta) = result.unwrap();
    assert_eq!(
        img.channels(),
        4,
        "decoded image should have 4 channels (RGBA)"
    );
    assert_eq!((img.width(), img.height()), (16, 12));
    std::fs::remove_file(&p).ok();
}

/// PNG 往返：读 → 写 PNG → 读回 → 宽高一致（fixture 测试内生成）。
#[tokio::test]
async fn test_std_roundtrip_png() {
    let reader = StdImageReader;
    let writer = StdImageWriter;
    let src = temp_path("jpg", "rt_src");
    let img = make_source();
    writer
        .write(&src, &img, &MetaDataBag::new(), &serde_json::json!({}))
        .await
        .expect("源 JPEG 生成失败");
    let (img, meta) = reader.read(&src, &serde_json::json!({})).await.unwrap();
    let tmp = temp_path("png", "rt_png");
    writer
        .write(&tmp, &img, &meta, &serde_json::json!({}))
        .await
        .expect("PNG 编码应成功");
    let (img2, _) = reader.read(&tmp, &serde_json::json!({})).await.unwrap();
    assert_eq!(img.width(), img2.width());
    assert_eq!(img.height(), img2.height());
    std::fs::remove_file(&tmp).ok();
    std::fs::remove_file(&src).ok();
}

#[tokio::test]
async fn test_std_read_nonexistent() {
    let reader = StdImageReader;
    let r = reader
        .read(Path::new("/nonexistent/file.jpg"), &serde_json::json!({}))
        .await;
    assert!(r.is_err());
}

/// HEIF：经 HeifWriter 生成 fixture 后真实解码。
#[tokio::test]
async fn test_heif_decode() {
    let p = temp_path("heic", "heif");
    HeifWriter
        .write(
            &p,
            &make_source(),
            &MetaDataBag::new(),
            &serde_json::json!({"quality": 80}),
        )
        .await
        .expect("HEIF fixture 生成失败");
    let reader = imgcore_io::readers::heif::HeifReader;
    let result = reader.read(&p, &serde_json::json!({})).await;
    assert!(result.is_ok(), "HEIF decode: {:?}", result.err());
    std::fs::remove_file(&p).ok();
}

/// JXL：经 JpegXlWriter 生成 fixture 后真实解码。
#[tokio::test]
async fn test_jpegxl_decode() {
    let p = temp_path("jxl", "jxl");
    JpegXlWriter
        .write(
            &p,
            &make_source(),
            &MetaDataBag::new(),
            &serde_json::json!({"effort": 1, "distance": 3.0}),
        )
        .await
        .expect("JXL fixture 生成失败");
    let reader = imgcore_io::readers::jxl::JpegXlReader;
    let result = reader.read(&p, &serde_json::json!({})).await;
    assert!(result.is_ok(), "JXL decode: {:?}", result.err());
    let (img, _) = result.unwrap();
    assert_eq!((img.width(), img.height()), (16, 12));
    assert_eq!(img.channels(), 4);
    std::fs::remove_file(&p).ok();
}

/// AVIF：经 AvifWriter 生成 fixture 后真实解码。
#[tokio::test]
async fn test_avif_decode() {
    let p = temp_path("avif", "avif");
    AvifWriter
        .write(
            &p,
            &make_source(),
            &MetaDataBag::new(),
            &serde_json::json!({"quality": 70, "speed": 6}),
        )
        .await
        .expect("AVIF fixture 生成失败");
    let reader = imgcore_io::readers::avif::AvifReader;
    let result = reader.read(&p, &serde_json::json!({})).await;
    assert!(result.is_ok(), "AVIF decode: {:?}", result.err());
    std::fs::remove_file(&p).ok();
}

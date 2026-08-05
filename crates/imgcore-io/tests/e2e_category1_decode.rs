//! F27 修复：解码 e2e 测试不再因 fixture 缺失而静默跳过。
//!
//! - JPEG/PNG/TIFF/WebP：测试内用 image crate 生成 fixture（临时目录），真实解码。
//! - JXL：经 JpegXlWriter 编码生成 fixture 再解码（真实往返）。
//! - AVIF：经 AvifWriter（ravif）生成 fixture 再经 AvifReader（libheif）解码。
//! - HEIC：经 HeifWriter（libheif）生成 fixture 再经 HeifReader 解码。
//! - DNG/CR2/NEF/ARW/RAF/ORF/RW2：相机 RAW 无法程序化生成，显式标注跳过
//!   （打印 SKIP 原因，不静默）。
use imgcore_io::readers::{
    avif::AvifReader, heif::HeifReader, jxl::JpegXlReader, raw::LibRawReader,
    standard::StdImageReader,
};
use imgcore_io::writers::avif::AvifWriter;
use imgcore_io::writers::heif::HeifWriter;
use imgcore_io::writers::jxl::JpegXlWriter;
use imgcore_io::{ImageReader, ImageWriter};
use imgcore_meta::MetaDataBag;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// 生成测试图像（16×12 渐变）并写入 `path`（image crate 编码）。
fn write_rgb_fixture(path: &Path, format: image::ImageFormat) {
    let mut img = image::RgbImage::new(16, 12);
    for y in 0..12 {
        for x in 0..16 {
            img.put_pixel(
                x,
                y,
                image::Rgb([(x * 16) as u8, (y * 21) as u8, 200u8]),
            );
        }
    }
    img.save_with_format(path, format)
        .expect("fixture 生成失败（image crate）");
}

/// 把 f32 图像经指定 writer 编码为 fixture。
async fn write_via_writer(path: &Path, writer: impl ImageWriter, params: &serde_json::Value) {
    let img = imgcore_buffer::ImageF32::new(16, 12, 4, imgcore_buffer::ColorSpaceTag::Srgb).unwrap();
    let shared = Arc::new(img);
    writer
        .write(path, &shared, &MetaDataBag::new(), params)
        .await
        .expect("fixture 编码失败");
}

fn fixture_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "imgcore_decode_e2e_{tag}_{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// 无法程序化生成的格式（相机 RAW）：显式标注跳过，不静默。
fn skip_raw(ext: &str) -> PathBuf {
    eprintln!(
        "SKIP: 无法程序化生成 {ext} 相机 RAW fixture（LibRaw 需真实相机文件），测试跳过"
    );
    PathBuf::new()
}

// ── JPEG（生成 fixture，真实解码）─────────────────────────────

#[tokio::test]
async fn test_decode_jpeg_std() {
    let dir = fixture_dir("jpeg");
    let p = dir.join("sample.jpg");
    write_rgb_fixture(&p, image::ImageFormat::Jpeg);
    let r = StdImageReader;
    let (img, _) = r
        .read(&p, &serde_json::json!({}))
        .await
        .expect("StdImageReader 应解码 JPEG");
    assert!(img.width() > 0 && img.height() > 0);
    assert_eq!(img.channels(), 4, "decoded image should have 4 channels (RGBA)");
    assert_eq!((img.width(), img.height()), (16, 12));
    std::fs::remove_dir_all(&dir).ok();
}

// ── PNG（生成 fixture，真实解码）──────────────────────────────

#[tokio::test]
async fn test_decode_png_std() {
    let dir = fixture_dir("png");
    let p = dir.join("sample.png");
    write_rgb_fixture(&p, image::ImageFormat::Png);
    let r = StdImageReader;
    let (img, _) = r
        .read(&p, &serde_json::json!({}))
        .await
        .expect("StdImageReader 应解码 PNG");
    assert_eq!((img.width(), img.height()), (16, 12));
    assert_eq!(img.channels(), 4);
    std::fs::remove_dir_all(&dir).ok();
}

// ── TIFF（生成 fixture，真实解码）─────────────────────────────

#[tokio::test]
async fn test_decode_tiff_std() {
    let dir = fixture_dir("tiff");
    let p = dir.join("sample.tiff");
    write_rgb_fixture(&p, image::ImageFormat::Tiff);
    let r = StdImageReader;
    let (img, _) = r
        .read(&p, &serde_json::json!({}))
        .await
        .expect("StdImageReader 应解码 TIFF");
    assert_eq!((img.width(), img.height()), (16, 12));
    assert_eq!(img.channels(), 4);
    std::fs::remove_dir_all(&dir).ok();
}

// ── WebP（生成 fixture，真实解码）─────────────────────────────

#[tokio::test]
async fn test_decode_webp_std() {
    let dir = fixture_dir("webp");
    let p = dir.join("sample.webp");
    write_rgb_fixture(&p, image::ImageFormat::WebP);
    let r = StdImageReader;
    let (img, _) = r
        .read(&p, &serde_json::json!({}))
        .await
        .expect("StdImageReader 应解码 WebP");
    assert_eq!((img.width(), img.height()), (16, 12));
    assert_eq!(img.channels(), 4);
    std::fs::remove_dir_all(&dir).ok();
}

// ── DNG (LibRaw) ──────────────────────────────────────────────

#[tokio::test]
async fn test_decode_dng_raw() {
    let p = skip_raw("dng");
    if p.as_os_str().is_empty() {
        return;
    }
    let r = LibRawReader;
    let result = r.read(&p, &serde_json::json!({})).await;
    assert!(
        result.is_ok(),
        "LibRawReader should decode DNG: {:?}",
        result.err()
    );
}

// ── JPEG-XL（编码生成 fixture，真实往返解码）──────────────────

#[tokio::test]
async fn test_decode_jxl() {
    let dir = fixture_dir("jxl");
    let p = dir.join("sample.jxl");
    write_via_writer(
        &p,
        JpegXlWriter,
        &serde_json::json!({"effort": 1, "distance": 3.0}),
    )
    .await;
    let r = JpegXlReader;
    let (img, _) = r
        .read(&p, &serde_json::json!({}))
        .await
        .expect("JpegXlReader 应解码 JXL");
    assert_eq!((img.width(), img.height()), (16, 12));
    assert_eq!(img.channels(), 4);
    std::fs::remove_dir_all(&dir).ok();
}

// ── HEIC（编码生成 fixture，真实往返解码）─────────────────────

#[tokio::test]
async fn test_decode_heic() {
    let dir = fixture_dir("heic");
    let p = dir.join("sample.heic");
    write_via_writer(
        &p,
        HeifWriter,
        &serde_json::json!({"quality": 80}),
    )
    .await;
    let r = HeifReader;
    let (img, _) = r
        .read(&p, &serde_json::json!({}))
        .await
        .expect("HeifReader 应解码 HEIC");
    assert_eq!((img.width(), img.height()), (16, 12));
    assert_eq!(img.channels(), 4);
    std::fs::remove_dir_all(&dir).ok();
}

// ── AVIF（编码生成 fixture，真实往返解码）─────────────────────

#[tokio::test]
async fn test_decode_avif() {
    let dir = fixture_dir("avif");
    let p = dir.join("sample.avif");
    write_via_writer(
        &p,
        AvifWriter,
        &serde_json::json!({"quality": 70, "speed": 6}),
    )
    .await;
    let r = AvifReader;
    let (img, _) = r
        .read(&p, &serde_json::json!({}))
        .await
        .expect("AvifReader 应解码 AVIF（libheif）");
    assert_eq!((img.width(), img.height()), (16, 12));
    assert_eq!(img.channels(), 4);
    std::fs::remove_dir_all(&dir).ok();
}

// ── RAW variants（无法生成，显式跳过）────────────────────────

#[tokio::test]
async fn test_decode_cr2_raw() {
    let p = skip_raw("cr2");
    if p.as_os_str().is_empty() {
        return;
    }
    let r = LibRawReader;
    let result = r.read(&p, &serde_json::json!({})).await;
    assert!(
        result.is_ok(),
        "LibRawReader should decode CR2: {:?}",
        result.err()
    );
}

#[tokio::test]
async fn test_decode_nef_raw() {
    let p = skip_raw("nef");
    if p.as_os_str().is_empty() {
        return;
    }
    let r = LibRawReader;
    let result = r.read(&p, &serde_json::json!({})).await;
    assert!(
        result.is_ok(),
        "LibRawReader should decode NEF: {:?}",
        result.err()
    );
}

#[tokio::test]
async fn test_decode_arw_raw() {
    let p = skip_raw("arw");
    if p.as_os_str().is_empty() {
        return;
    }
    let r = LibRawReader;
    let result = r.read(&p, &serde_json::json!({})).await;
    assert!(
        result.is_ok(),
        "LibRawReader should decode ARW: {:?}",
        result.err()
    );
}

#[tokio::test]
async fn test_decode_raf_raw() {
    let p = skip_raw("raf");
    if p.as_os_str().is_empty() {
        return;
    }
    let r = LibRawReader;
    let result = r.read(&p, &serde_json::json!({})).await;
    assert!(
        result.is_ok(),
        "LibRawReader should decode RAF: {:?}",
        result.err()
    );
}

#[tokio::test]
async fn test_decode_orf_raw() {
    let p = skip_raw("orf");
    if p.as_os_str().is_empty() {
        return;
    }
    let r = LibRawReader;
    let result = r.read(&p, &serde_json::json!({})).await;
    assert!(
        result.is_ok(),
        "LibRawReader should decode ORF: {:?}",
        result.err()
    );
}

#[tokio::test]
async fn test_decode_rw2_raw() {
    let p = skip_raw("rw2");
    if p.as_os_str().is_empty() {
        return;
    }
    let r = LibRawReader;
    let result = r.read(&p, &serde_json::json!({})).await;
    assert!(
        result.is_ok(),
        "LibRawReader should decode RW2: {:?}",
        result.err()
    );
}

// ── Non-existent file ─────────────────────────────────────────

#[tokio::test]
async fn test_decode_nonexistent() {
    let r = StdImageReader;
    let result = r
        .read(Path::new("/nonexistent/file.jpg"), &serde_json::json!({}))
        .await;
    assert!(result.is_err(), "should return error for non-existent file");
}

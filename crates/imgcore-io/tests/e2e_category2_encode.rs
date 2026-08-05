//! F27 修复：编码 e2e 测试不再静默吞错。
//!
//! - 源图在测试内生成（不再依赖 tests/fixtures 目录）。
//! - writer 编码失败直接断言失败（不再"note: may be stub"后静默通过）。
//! - AVIF/HEIF 已真实实现（ravif / libheif），roundtrip 为有效断言。
use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_io::readers::jxl::JpegXlReader;
use imgcore_io::readers::standard::StdImageReader;
use imgcore_io::writers::avif::AvifWriter;
use imgcore_io::writers::heif::HeifWriter;
use imgcore_io::writers::jxl::JpegXlWriter;
use imgcore_io::writers::standard::StdImageWriter;
use imgcore_io::{ImageReader, ImageWriter};
use imgcore_meta::MetaDataBag;
use std::path::PathBuf;
use std::sync::Arc;

/// 生成源图像（16×12 渐变 f32）——不依赖外部 fixture。
fn make_source() -> Arc<ImageF32> {
    let mut img = ImageF32::new(16, 12, 4, ColorSpaceTag::Srgb).unwrap();
    for y in 0..12 {
        for x in 0..16 {
            let p = img.pixel_mut(x, y);
            p[0] = x as f32 / 16.0;
            p[1] = y as f32 / 12.0;
            p[2] = 0.5;
            p[3] = 1.0;
        }
    }
    Arc::new(img)
}

fn temp_path(ext: &str, tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "imgcore_enc_{tag}_{}_{:?}.{ext}",
        std::process::id(),
        std::thread::current().id()
    ))
}

/// 编码 → 解码回环：编码失败直接断言（不静默）；解码后宽高一致。
async fn roundtrip_encode(
    tag: &str,
    writer: impl ImageWriter,
    ext: &str,
    params: &serde_json::Value,
) {
    let img = make_source();
    let tmp = temp_path(ext, tag);
    writer
        .write(&tmp, &img, &MetaDataBag::new(), params)
        .await
        .unwrap_or_else(|e| panic!("{tag} 编码应成功（非存根）: {e}"));
    assert!(
        tmp.exists() && tmp.metadata().unwrap().len() > 0,
        "{tag} 应真实落盘"
    );

    // 按扩展名分派 reader：StdImageReader 不支持 jxl/avif/heic，
    // 旧代码用错 reader 解码失败后静默 return（吞掉错误）。
    let img2 = match ext {
        "jxl" => {
            let (i, _) = JpegXlReader
                .read(&tmp, &serde_json::json!({}))
                .await
                .unwrap_or_else(|e| panic!("{tag} 编码输出应可被 JpegXlReader 解码: {e}"));
            i
        }
        "avif" => {
            let (i, _) = imgcore_io::readers::avif::AvifReader
                .read(&tmp, &serde_json::json!({}))
                .await
                .unwrap_or_else(|e| panic!("{tag} 编码输出应可被 AvifReader 解码: {e}"));
            i
        }
        "heic" | "heif" => {
            let (i, _) = imgcore_io::readers::heif::HeifReader
                .read(&tmp, &serde_json::json!({}))
                .await
                .unwrap_or_else(|e| panic!("{tag} 编码输出应可被 HeifReader 解码: {e}"));
            i
        }
        _ => {
            let (i, _) = StdImageReader
                .read(&tmp, &serde_json::json!({}))
                .await
                .unwrap_or_else(|e| panic!("{tag} 编码输出应可解码: {e}"));
            i
        }
    };
    assert_eq!(img.width(), img2.width(), "{tag} width 应一致");
    assert_eq!(img.height(), img2.height(), "{tag} height 应一致");

    std::fs::remove_file(&tmp).ok();
}

// ── JPEG roundtrip ────────────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_jpeg() {
    roundtrip_encode("jpeg", StdImageWriter, "jpg", &serde_json::json!({"quality": 90})).await;
}

#[tokio::test]
async fn test_roundtrip_jpeg_high_quality() {
    roundtrip_encode("jpeg_hq", StdImageWriter, "jpg", &serde_json::json!({"quality": 98})).await;
}

#[tokio::test]
async fn test_roundtrip_jpeg_low_quality() {
    roundtrip_encode("jpeg_lq", StdImageWriter, "jpg", &serde_json::json!({"quality": 30})).await;
}

// ── PNG roundtrip ─────────────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_png() {
    roundtrip_encode("png", StdImageWriter, "png", &serde_json::json!({})).await;
}

#[tokio::test]
async fn test_roundtrip_png_compressed() {
    roundtrip_encode(
        "png_c",
        StdImageWriter,
        "png",
        &serde_json::json!({"compression": "deflate"}),
    )
    .await;
}

// ── TIFF roundtrip ────────────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_tiff() {
    roundtrip_encode("tiff", StdImageWriter, "tiff", &serde_json::json!({})).await;
}

// ── WebP roundtrip ────────────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_webp() {
    roundtrip_encode("webp", StdImageWriter, "webp", &serde_json::json!({})).await;
}

// ── BMP roundtrip ─────────────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_bmp() {
    roundtrip_encode("bmp", StdImageWriter, "bmp", &serde_json::json!({})).await;
}

// ── JPEG-XL roundtrip ─────────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_jxl_fast() {
    roundtrip_encode(
        "jxl_fast",
        JpegXlWriter,
        "jxl",
        &serde_json::json!({"effort": 1, "distance": 3.0}),
    )
    .await;
}

#[tokio::test]
async fn test_roundtrip_jxl_quality() {
    roundtrip_encode(
        "jxl_q",
        JpegXlWriter,
        "jxl",
        &serde_json::json!({"effort": 3, "distance": 1.0}),
    )
    .await;
}

// ── AVIF roundtrip（F21 修复后为真实编码）─────────────────────

#[tokio::test]
async fn test_roundtrip_avif() {
    roundtrip_encode(
        "avif",
        AvifWriter,
        "avif",
        &serde_json::json!({"quality": 70, "speed": 6}),
    )
    .await;
}

// ── HEIF roundtrip（F21 修复后为真实编码）─────────────────────

#[tokio::test]
async fn test_roundtrip_heif() {
    roundtrip_encode(
        "heif",
        HeifWriter,
        "heic",
        &serde_json::json!({"quality": 80}),
    )
    .await;
}

// ── 编码参数行为（F21）────────────────────────────────────────

/// quality 越界经 writer 钳制后仍成功编码（回归）。
#[tokio::test]
async fn test_roundtrip_jpeg_quality_clamped() {
    let img = make_source();
    let tmp = temp_path("jpg", "jpeg_q_clamp");
    StdImageWriter
        .write(&tmp, &img, &MetaDataBag::new(), &serde_json::json!({"quality": 500}))
        .await
        .expect("quality=500 应被钳制而非失败");
    assert!(tmp.exists());
    std::fs::remove_file(&tmp).ok();
}

/// PNG 的 compression=none 也应成功编码。
#[tokio::test]
async fn test_roundtrip_png_no_compression() {
    roundtrip_encode(
        "png_none",
        StdImageWriter,
        "png",
        &serde_json::json!({"compression": "none"}),
    )
    .await;
}

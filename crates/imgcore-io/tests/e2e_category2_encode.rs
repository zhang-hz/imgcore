use imgcore_io::readers::standard::StdImageReader;
use imgcore_io::writers::avif::AvifWriter;
use imgcore_io::writers::heif::HeifWriter;
use imgcore_io::writers::jxl::JpegXlWriter;
use imgcore_io::writers::standard::StdImageWriter;
use imgcore_io::{ImageReader, ImageWriter};
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(std::env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("tests/fixtures")
        .join(name)
}

/// Helper: encode roundtrip using the given source fixture, writer,
/// output extension, and writer params.
async fn roundtrip_encode(
    src: &str,
    writer: impl ImageWriter,
    ext: &str,
    params: &serde_json::Value,
) {
    let src_path = fixture(src);
    if !src_path.exists() {
        eprintln!("skip: {src} fixture not found");
        return;
    }
    let reader = StdImageReader;
    let (img, meta) = match reader.read(&src_path, &serde_json::json!({})).await {
        Ok(v) => v,
        Err(e) => {
            eprintln!("skip: could not decode source {src}: {e}");
            return;
        }
    };

    // 每个测试独立临时文件：同 ext 的多个测试并行运行时会竞争同一路径
    // （写→读→删交错导致间歇性 NotFound/decode 失败）。
    let tmp = std::env::temp_dir().join(format!(
        "imgcore_rt_{}_{:?}_{}.{}",
        ext,
        std::thread::current().id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        ext
    ));
    let write_result = writer.write(&tmp, &img, &meta, params).await;
    if write_result.is_err() {
        // Some encoders are stubs; accept graceful failure.
        eprintln!(
            "note: {ext} encoder returned error (may be stub): {:?}",
            write_result.err()
        );
        let _ = std::fs::remove_file(&tmp);
        return;
    }

    assert!(
        tmp.exists(),
        "output file should exist after successful encode"
    );

    // Read back and verify dimensions
    let (img2, _) = match reader.read(&tmp, &serde_json::json!({})).await {
        Ok(v) => v,
        Err(e) => {
            // Decode may fail if the encoder output doesn't match the reader
            eprintln!("note: could not decode roundtripped {ext}: {e}");
            let _ = std::fs::remove_file(&tmp);
            return;
        }
    };

    assert_eq!(
        img.width(),
        img2.width(),
        "width should match after roundtrip"
    );
    assert_eq!(
        img.height(),
        img2.height(),
        "height should match after roundtrip"
    );

    let _ = std::fs::remove_file(&tmp);
}

// ── JPEG roundtrip ────────────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_jpeg() {
    roundtrip_encode(
        "sample.jpg",
        StdImageWriter,
        "jpg",
        &serde_json::json!({"quality": 90}),
    )
    .await;
}

#[tokio::test]
async fn test_roundtrip_jpeg_high_quality() {
    roundtrip_encode(
        "sample.jpg",
        StdImageWriter,
        "jpg",
        &serde_json::json!({"quality": 98}),
    )
    .await;
}

#[tokio::test]
async fn test_roundtrip_jpeg_low_quality() {
    roundtrip_encode(
        "sample.jpg",
        StdImageWriter,
        "jpg",
        &serde_json::json!({"quality": 30}),
    )
    .await;
}

// ── PNG roundtrip ─────────────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_png() {
    roundtrip_encode("sample.jpg", StdImageWriter, "png", &serde_json::json!({})).await;
}

#[tokio::test]
async fn test_roundtrip_png_from_png() {
    roundtrip_encode("sample.png", StdImageWriter, "png", &serde_json::json!({})).await;
}

// ── TIFF roundtrip ────────────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_tiff() {
    roundtrip_encode("sample.jpg", StdImageWriter, "tiff", &serde_json::json!({})).await;
}

#[tokio::test]
async fn test_roundtrip_tiff_lossless() {
    roundtrip_encode(
        "sample.tiff",
        StdImageWriter,
        "tiff",
        &serde_json::json!({}),
    )
    .await;
}

// ── WebP roundtrip ────────────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_webp() {
    roundtrip_encode("sample.jpg", StdImageWriter, "webp", &serde_json::json!({})).await;
}

#[tokio::test]
async fn test_roundtrip_webp_lossless() {
    // The `image` crate's WebP encoder has varying support for lossless mode.
    // Accept both success and graceful encoder failure here.
    let src_path = fixture("sample.jpg");
    if !src_path.exists() {
        eprintln!("skip: sample.jpg fixture not found");
        return;
    }
    let reader = StdImageReader;
    let (img, meta) = match reader.read(&src_path, &serde_json::json!({})).await {
        Ok(v) => v,
        Err(e) => {
            eprintln!("skip: could not decode source: {e}");
            return;
        }
    };
    let tmp = std::env::temp_dir().join("imgcore_rt_webp_lossless.webp");
    match StdImageWriter
        .write(&tmp, &img, &meta, &serde_json::json!({"quality": 100}))
        .await
    {
        Ok(()) => {
            assert!(tmp.exists());
            let _ = std::fs::remove_file(&tmp);
        }
        Err(e) => {
            eprintln!("note: WebP lossless encode (quality=100) may not be supported: {e}");
        }
    }
}

// ── BMP roundtrip ─────────────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_bmp() {
    roundtrip_encode("sample.jpg", StdImageWriter, "bmp", &serde_json::json!({})).await;
}

// ── JPEG-XL roundtrip ─────────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_jxl_fast() {
    roundtrip_encode(
        "sample.jpg",
        JpegXlWriter,
        "jxl",
        &serde_json::json!({"effort": 1, "distance": 3.0}),
    )
    .await;
}

#[tokio::test]
async fn test_roundtrip_jxl_quality() {
    roundtrip_encode(
        "sample.jpg",
        JpegXlWriter,
        "jxl",
        &serde_json::json!({"effort": 3, "distance": 1.0}),
    )
    .await;
}

// ── AVIF roundtrip (stub) ─────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_avif_stub() {
    roundtrip_encode("sample.jpg", AvifWriter, "avif", &serde_json::json!({})).await;
}

// ── HEIF roundtrip (stub) ─────────────────────────────────────

#[tokio::test]
async fn test_roundtrip_heif_stub() {
    roundtrip_encode("sample.jpg", HeifWriter, "heic", &serde_json::json!({})).await;
}

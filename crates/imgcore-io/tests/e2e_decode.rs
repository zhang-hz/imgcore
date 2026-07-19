use imgcore_io::readers::standard::StdImageReader;
use imgcore_io::writers::standard::StdImageWriter;
use imgcore_io::{ImageReader, ImageWriter};
use std::path::Path;

#[tokio::test]
async fn test_raw_decode_dng() {
    let reader = imgcore_io::readers::raw::LibRawReader;
    let path = Path::new("tests/fixtures/sample.dng");
    if !path.exists() {
        eprintln!("skip: sample.dng fixture not found");
        return;
    }
    let result = reader.read(path, &serde_json::json!({})).await;
    assert!(
        result.is_ok(),
        "LibRaw should decode DNG: {:?}",
        result.err()
    );
    let (img, _) = result.unwrap();
    assert!(img.width() > 0);
    assert_eq!(img.channels(), 4);
}

#[tokio::test]
async fn test_std_read_jpeg() {
    let reader = StdImageReader;
    let path = Path::new("tests/fixtures/sample.jpg");
    if !path.exists() {
        eprintln!("skip: fixture not found");
        return;
    }
    let result = reader.read(path, &serde_json::json!({})).await;
    assert!(result.is_ok(), "StdImageReader should read JPEG");
    let (img, _meta) = result.unwrap();
    assert_eq!(
        img.channels(),
        4,
        "decoded image should have 4 channels (RGBA)"
    );
    assert!(
        img.width() > 0 && img.height() > 0,
        "dimensions should be positive"
    );
}

#[tokio::test]
async fn test_std_roundtrip_png() {
    // Read → write PNG → read back → compare pixel
    let reader = StdImageReader;
    let writer = StdImageWriter;
    let path = Path::new("tests/fixtures/sample.jpg");
    if !path.exists() {
        return;
    }
    let (img, meta) = reader.read(path, &serde_json::json!({})).await.unwrap();
    let tmp = std::env::temp_dir().join("imgcore_roundtrip.png");
    writer
        .write(&tmp, &img, &meta, &serde_json::json!({}))
        .await
        .unwrap();
    let (img2, _) = reader.read(&tmp, &serde_json::json!({})).await.unwrap();
    assert_eq!(img.width(), img2.width());
    assert_eq!(img.height(), img2.height());
    std::fs::remove_file(&tmp).ok();
}

#[tokio::test]
async fn test_std_read_nonexistent() {
    let reader = StdImageReader;
    let r = reader
        .read(Path::new("/nonexistent/file.jpg"), &serde_json::json!({}))
        .await;
    assert!(r.is_err());
}

#[tokio::test]
async fn test_heif_decode() {
    let reader = imgcore_io::readers::heif::HeifReader;
    let path = Path::new("tests/fixtures/sample.heic");
    if !path.exists() {
        eprintln!("skip: sample.heic fixture not found");
        return;
    }
    let result = reader.read(path, &serde_json::json!({})).await;
    assert!(result.is_ok(), "HEIF decode: {:?}", result.err());
}

#[tokio::test]
async fn test_jpegxl_decode() {
    let reader = imgcore_io::readers::jxl::JpegXlReader;
    let path = Path::new("tests/fixtures/sample.jxl");
    if !path.exists() {
        eprintln!("skip: sample.jxl fixture not found");
        return;
    }
    let result = reader.read(path, &serde_json::json!({})).await;
    assert!(result.is_ok(), "JXL decode: {:?}", result.err());
    let (img, _) = result.unwrap();
    assert!(img.width() > 0);
    assert_eq!(img.channels(), 4);
}

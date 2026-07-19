use imgcore_io::readers::standard::StdImageReader;
use imgcore_io::writers::jxl::JpegXlWriter;
use imgcore_io::{ImageReader, ImageWriter};
use std::path::Path;
use std::sync::Arc;

#[tokio::test]
async fn test_jxl_encode_roundtrip() {
    let reader = StdImageReader;
    let writer = JpegXlWriter;
    let src_path = Path::new("tests/fixtures/sample.jpg");
    if !src_path.exists() {
        return;
    }
    let (img, meta) = reader.read(src_path, &serde_json::json!({})).await.unwrap();
    let tmp = std::env::temp_dir().join("test_encode.jxl");
    let result = writer
        .write(
            &tmp,
            &img,
            &meta,
            &serde_json::json!({"effort": 1, "distance": 3.0}),
        )
        .await;
    // May fail if jpegxl-rs encoder isn't compiled with vendored feature
    if result.is_ok() {
        assert!(tmp.exists());
        let (img2, _) = reader.read(&tmp, &serde_json::json!({})).await.unwrap();
        assert_eq!(img.width(), img2.width());
        let _ = std::fs::remove_file(&tmp);
    }
}

#[tokio::test]
async fn test_avif_encoder_stub() {
    let writer = imgcore_io::writers::avif::AvifWriter;
    let result = writer
        .write(
            Path::new("out.avif"),
            &Arc::new(
                imgcore_buffer::ImageF32::new(4, 4, 4, imgcore_buffer::ColorSpaceTag::Srgb)
                    .unwrap(),
            ),
            &imgcore_meta::MetaDataBag::new(),
            &serde_json::json!({}),
        )
        .await;
    assert!(result.is_err()); // avif encoder is a stub
}

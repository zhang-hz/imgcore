//! F27 修复：JXL 编码往返不再静默吞错；AVIF 存根断言替换为真实编码测试。
//!
//! 旧版：fixture 缺失直接 return（静默跳过）；编码失败仅打印 note 后 return
//! （吞掉失败）；test_avif_encoder_stub 断言"仍是存根"。
//! 新版：源图测试内生成，编码失败即断言失败，AVIF 走真实 ravif 编码。
use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_io::readers::jxl::JpegXlReader;
use imgcore_io::writers::avif::AvifWriter;
use imgcore_io::writers::jxl::JpegXlWriter;
use imgcore_io::{ImageReader, ImageWriter};
use imgcore_meta::MetaDataBag;
use std::path::Path;
use std::sync::Arc;

fn make_source(width: u32, height: u32) -> Arc<ImageF32> {
    let mut img = ImageF32::new(width, height, 4, ColorSpaceTag::Srgb).unwrap();
    for y in 0..height {
        for x in 0..width {
            let p = img.pixel_mut(x, y);
            p[0] = x as f32 / width as f32;
            p[1] = y as f32 / height as f32;
            p[2] = 0.5;
            p[3] = 1.0;
        }
    }
    Arc::new(img)
}

fn temp_path(ext: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "imgcore_e2e_enc_{ext}_{}_{:?}.{ext}",
        std::process::id(),
        std::thread::current().id()
    ))
}

/// F27 回归：JXL 编码失败不再静默通过——写盘必须成功，读回宽高一致。
#[tokio::test]
async fn test_jxl_encode_roundtrip() {
    let writer = JpegXlWriter;
    let img = make_source(16, 12);
    let tmp = temp_path("jxl");
    writer
        .write(
            &tmp,
            &img,
            &MetaDataBag::new(),
            &serde_json::json!({"effort": 1, "distance": 3.0}),
        )
        .await
        .expect("JXL 编码必须成功（不再静默吞错）");
    assert!(tmp.exists() && tmp.metadata().unwrap().len() > 0, "JXL 应真实落盘");

    // JpegXlReader 读回
    let (img2, _) = JpegXlReader
        .read(&tmp, &serde_json::json!({}))
        .await
        .expect("JXL 解码应成功");
    assert_eq!((img2.width(), img2.height()), (16, 12));
    std::fs::remove_file(&tmp).ok();
}

/// F27 修复：AVIF 编码器不再是存根——真实 ravif 编码成功。
#[tokio::test]
async fn test_avif_encoder_real() {
    let writer = AvifWriter;
    let tmp = temp_path("avif");
    let result = writer
        .write(
            &tmp,
            &make_source(8, 8),
            &MetaDataBag::new(),
            &serde_json::json!({"quality": 60, "speed": 7}),
        )
        .await;
    result.expect("AVIF 编码应成功（ravif 已集成，不再是存根）");
    assert!(tmp.exists() && tmp.metadata().unwrap().len() > 0, "AVIF 应真实落盘");
    std::fs::remove_file(&tmp).ok();
}

/// 无效路径的写入返回错误（写盘失败路径仍有断言）。
#[tokio::test]
async fn test_write_to_invalid_path_errors() {
    let writer = AvifWriter;
    let result = writer
        .write(
            Path::new("/nonexistent-dir/out.avif"),
            &make_source(4, 4),
            &MetaDataBag::new(),
            &serde_json::json!({}),
        )
        .await;
    assert!(result.is_err(), "无效路径写入应报错");
}

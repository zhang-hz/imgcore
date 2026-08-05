//! F21 回归：StdImageWriter 元数据往返与编码参数行为。
//!
//! 覆盖：
//! - EXIF 往返：bag 含关键文本标签 → 写 JPEG → 读回关键字段保留（F21 HIGH）
//! - quality 钳制：越界值不截断、不 panic（F21 MEDIUM）
//! - PNG compression 参数生效：none/deflate 可编码（F21 MEDIUM）
//! - CodecRegistry::write_with_params 透传 quality（F21 MEDIUM）
use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_io::readers::standard::StdImageReader;
use imgcore_io::registry::register_all_builtin;
use imgcore_io::writers::standard::StdImageWriter;
use imgcore_io::{CodecRegistry, ImageReader, ImageWriter};
use imgcore_meta::{ExifValue, MetaDataBag};
use std::path::PathBuf;
use std::sync::Arc;

/// 生成带纯色像素的测试图像。
fn make_image(width: u32, height: u32, rgb: [f32; 3]) -> ImageF32 {
    let mut img = ImageF32::new(width, height, 4, ColorSpaceTag::Srgb).unwrap();
    for y in 0..height {
        for x in 0..width {
            let p = img.pixel_mut(x, y);
            p[0] = rgb[0];
            p[1] = rgb[1];
            p[2] = rgb[2];
            p[3] = 1.0;
        }
    }
    img
}

fn temp_path(ext: &str, tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "imgcore_wm_{tag}_{}_{:?}.{ext}",
        std::process::id(),
        std::thread::current().id()
    ))
}

/// 构造含 EXIF 文本标签的 bag（模拟真实读盘结果）。
fn bag_with_exif() -> MetaDataBag {
    let mut bag = MetaDataBag::new();
    bag.exif.tags.insert("Make".into(), ExifValue::Text("Canon".into()));
    bag.exif
        .tags
        .insert("Model".into(), ExifValue::Text("EOS R5".into()));
    // DateTime 系列标签用 kamadak 的 display 表示（"YYYY-MM-DD HH:MM:SS"）：
    // 生产 read_exif 的 bag 即此格式，往返无变化
    bag.exif.tags.insert(
        "DateTime".into(),
        ExifValue::Text("2024-01-15 10:30:00".into()),
    );
    bag.exif.tags.insert(
        "DateTimeOriginal".into(),
        ExifValue::Text("2024-01-15 10:30:00".into()),
    );
    bag.exif
        .tags
        .insert("Artist".into(), ExifValue::Text("Audit Tester".into()));
    bag.exif
        .tags
        .insert("Copyright".into(), ExifValue::Text("(c) 2024".into()));
    bag
}

/// F21 HIGH 回归：读 → 写 → 读 的 EXIF 关键字段往返保留。
#[tokio::test]
async fn exif_roundtrip_through_jpeg_writer() {
    let img = Arc::new(make_image(16, 16, [0.5, 0.25, 0.75]));
    let meta = bag_with_exif();
    let out = temp_path("jpg", "exif_rt");

    StdImageWriter
        .write(&out, &img, &meta, &serde_json::json!({"quality": 90}))
        .await
        .expect("JPEG 编码应成功");
    assert!(out.exists(), "JPEG 应真实落盘");

    // 用独立读路径（kamadak）读回 EXIF。生产 read_exif 以
    // display_value 存储（kamadak 对 ASCII 字符串加引号），
    // 写回时原样写入，因此往返后仍是同一表示（含引号）。
    let exif = imgcore_io::metadata::exif::read_exif(&out).expect("读回 EXIF 应成功");
    for (key, expected) in [
        ("Make", "\"Canon\""),
        ("Model", "\"EOS R5\""),
        // DateTime 系列被 kamadak 解析为日期类型，display 无引号
        ("DateTime", "2024-01-15 10:30:00"),
        ("DateTimeOriginal", "2024-01-15 10:30:00"),
        ("Artist", "\"Audit Tester\""),
        ("Copyright", "\"(c) 2024\""),
    ] {
        assert_eq!(
            exif.tags.get(key).map(|v| v.to_string()).as_deref(),
            Some(expected),
            "EXIF 标签 {key} 往返丢失/损坏"
        );
    }

    // 图像本身仍可被 StdImageReader 解码
    let (img2, _) = StdImageReader
        .read(&out, &serde_json::json!({}))
        .await
        .expect("JPEG 应可解码");
    assert_eq!((img2.width(), img2.height()), (16, 16));

    std::fs::remove_file(&out).ok();
}

/// F21 HIGH 回归：空 bag 写 JPEG 不生成 EXIF、不报错。
#[tokio::test]
async fn exif_empty_bag_writes_clean_jpeg() {
    let img = Arc::new(make_image(8, 8, [0.1, 0.2, 0.3]));
    let out = temp_path("jpg", "exif_empty");
    StdImageWriter
        .write(&out, &img, &MetaDataBag::new(), &serde_json::json!({}))
        .await
        .expect("空 bag JPEG 编码应成功");
    assert!(out.exists());
    std::fs::remove_file(&out).ok();
}

/// F21 MEDIUM 回归：quality 越界被钳制到 [1,100]，不截断不 panic。
#[tokio::test]
async fn quality_out_of_range_is_clamped() {
    let img = Arc::new(make_image(8, 8, [0.9, 0.1, 0.4]));
    // 旧代码：quality=300 → `as u8` 截断为 44；0 → 非法编码器参数
    for quality in [0i64, -5, 101, 300, 65536] {
        let out = temp_path("jpg", &format!("q{quality}"));
        StdImageWriter
            .write(&out, &img, &MetaDataBag::new(), &serde_json::json!({"quality": quality}))
            .await
            .unwrap_or_else(|e| panic!("quality={quality} 应被钳制而非报错: {e}"));
        assert!(out.exists(), "quality={quality} 应能正常编码");
        std::fs::remove_file(&out).ok();
    }
    // 边界值
    for quality in [1i64, 50, 100] {
        let out = temp_path("jpg", &format!("qb{quality}"));
        StdImageWriter
            .write(&out, &img, &MetaDataBag::new(), &serde_json::json!({"quality": quality}))
            .await
            .unwrap_or_else(|e| panic!("quality={quality} 应合法: {e}"));
        std::fs::remove_file(&out).ok();
    }
}

/// F21 MEDIUM 回归：compression 参数对 PNG 生效（none/deflate/lzw 均可编码）。
#[tokio::test]
async fn png_compression_param_encodes() {
    let img = Arc::new(make_image(8, 8, [0.2, 0.6, 0.1]));
    for compression in ["none", "lzw", "deflate"] {
        let out = temp_path("png", compression);
        StdImageWriter
            .write(
                &out,
                &img,
                &MetaDataBag::new(),
                &serde_json::json!({"compression": compression}),
            )
            .await
            .unwrap_or_else(|e| panic!("compression={compression} 应可编码: {e}"));
        let (img2, _) = StdImageReader
            .read(&out, &serde_json::json!({}))
            .await
            .unwrap_or_else(|e| panic!("compression={compression} 输出应可解码: {e}"));
        assert_eq!((img2.width(), img2.height()), (8, 8));
        std::fs::remove_file(&out).ok();
    }
}

/// F21 MEDIUM 回归：CodecRegistry::write_with_params 把 quality 透传给 writer。
#[tokio::test]
async fn registry_write_with_params_passes_quality() {
    let mut registry = CodecRegistry::new();
    register_all_builtin(&mut registry);
    let img = Arc::new(make_image(8, 8, [0.3, 0.3, 0.3]));

    // 越界 quality 经注册表路径也应钳制而非失败
    let out = temp_path("jpg", "registry_q");
    registry
        .write_with_params(&out, &img, &MetaDataBag::new(), &serde_json::json!({"quality": 1000}))
        .await
        .expect("注册表路径应透传参数并成功编码");
    assert!(out.exists());
    std::fs::remove_file(&out).ok();

    // 旧签名 write 保持可用（无参数）
    let out2 = temp_path("png", "registry_old");
    registry
        .write(&out2, &img, &MetaDataBag::new())
        .await
        .expect("write 兼容签名应可用");
    std::fs::remove_file(&out2).ok();
}

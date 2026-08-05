//! P1-A 缩略图磁盘缓存与 EXIF 方向回归测试（审计 F24 / F21）。
//!
//! 覆盖：
//! - 缓存按字节预算逐出（LRU 最久未用先逐出）、单图超预算不缓存而非报错
//! - get_or_generate_file 落盘 JPEG、二次调用命中磁盘缓存不重新解码
//! - 生成链应用 EXIF 方向（竖拍照片缩略图转正）

use image::GenericImageView;
use imgcore_buffer::{ColorSpaceTag, ImageF32, Orientation};
use imgcore_meta::MetaDataBag;
use imgcore_thumb::{ThumbnailCache, ThumbnailGenerator, ThumbnailSize};
use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;

/// 构造带 EXIF Orientation 标签（值 1-8）的 JPEG：先用 image crate 编码一张
/// WxH 图片，再把手工构造的最小 EXIF APP1 段（TIFF LittleEndian，仅
/// Orientation SHORT 条目）插入 SOI 之后。内容为左红右蓝——方向应用后
/// 非对称图案可验证旋转是否正确。
fn jpeg_with_exif_orientation(width: u32, height: u32, orientation: u16) -> Vec<u8> {
    let rgb = image::RgbImage::from_fn(width, height, |x, _y| {
        if x < width / 2 {
            image::Rgb([255u8, 0, 0])
        } else {
            image::Rgb([0u8, 0, 255])
        }
    });
    let mut base = Vec::new();
    rgb.write_to(
        &mut std::io::Cursor::new(&mut base),
        image::ImageFormat::Jpeg,
    )
    .unwrap();
    let mut app1 = Vec::new();
    app1.extend_from_slice(b"Exif\x00\x00");
    app1.extend_from_slice(&[0x49, 0x49, 0x2A, 0x00]); // II*\0
    app1.extend_from_slice(&[0x08, 0x00, 0x00, 0x00]); // IFD offset = 8
    app1.extend_from_slice(&[0x01, 0x00]); // 条目数 = 1
    app1.extend_from_slice(&[0x12, 0x01]); // tag = 0x0112 Orientation
    app1.extend_from_slice(&[0x03, 0x00]); // type = SHORT
    app1.extend_from_slice(&[0x01, 0x00, 0x00, 0x00]); // count = 1
    app1.extend_from_slice(&orientation.to_le_bytes()); // 值（SHORT 占 4 字节槽位）
    app1.extend_from_slice(&[0x00, 0x00]); // 值槽位高位补齐
    app1.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]); // next IFD = 0
    let seg_len = (app1.len() + 2) as u16;
    let mut out = Vec::new();
    out.extend_from_slice(&[0xFF, 0xD8]); // SOI
    out.extend_from_slice(&[0xFF, 0xE1]); // APP1
    out.extend_from_slice(&seg_len.to_be_bytes());
    out.extend_from_slice(&app1);
    out.extend_from_slice(&base[2..]); // 跳过原 SOI 的其余字节
    out
}

/// 缓存按字节预算逐出：总占用超出预算时最久未用的条目先被逐出。
#[test]
fn test_cache_evicts_by_byte_budget() {
    let cache = ThumbnailCache::with_budget_bytes(160 * 1024); // 160KB ≈ 2.5 张 64KB 图
                                                               // 64x64 f32 RGBA = 64KB
    let img = || Arc::new(ImageF32::new(64, 64, 4, ColorSpaceTag::Srgb).unwrap());
    let id1 = Uuid::new_v4();
    let id2 = Uuid::new_v4();
    let id3 = Uuid::new_v4();
    cache.put(id1, ThumbnailSize::Small, img()).unwrap();
    cache.put(id2, ThumbnailSize::Small, img()).unwrap();
    cache.put(id3, ThumbnailSize::Small, img()).unwrap();
    // 3 × 64KB = 192KB > 160KB：逐出 1 条；LRU 顺序保证最早写入的 id1 先出，
    // id2/id3 保留（128KB ≤ 160KB）
    assert!(
        cache.get(id1, ThumbnailSize::Small).is_none(),
        "oldest must be evicted first"
    );
    assert!(cache.get(id2, ThumbnailSize::Small).is_some());
    assert!(cache.get(id3, ThumbnailSize::Small).is_some());
    assert!(
        cache.used_bytes() <= 160 * 1024,
        "used bytes must respect budget"
    );
}

/// 单图超过总预算：不缓存（put 成功返回）而非报错；get 返回 None。
#[test]
fn test_cache_oversized_image_not_cached() {
    let cache = ThumbnailCache::with_budget_bytes(1024); // 1KB
    let id = Uuid::new_v4();
    let img = Arc::new(ImageF32::new(64, 64, 4, ColorSpaceTag::Srgb).unwrap());
    cache.put(id, ThumbnailSize::Small, img).unwrap(); // 不应 Err
    assert!(
        cache.get(id, ThumbnailSize::Small).is_none(),
        "oversized image must not be cached"
    );
}

/// get_or_generate_file：落盘 JPEG；二次调用命中磁盘缓存（mtime 不变，
/// 不重新解码）；返回路径为可解析的绝对路径。
#[test]
fn test_get_or_generate_file_disk_cache() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("src.jpg");
    std::fs::write(&src, jpeg_with_exif_orientation(8, 4, 1)).unwrap();

    let cache = ThumbnailCache::new(10);
    let gen = ThumbnailGenerator::new(cache);
    let id = Uuid::new_v4();
    let meta = MetaDataBag::default();
    let out_dir = dir.path().join("thumbs");

    let p1 = gen
        .get_or_generate_file(id, &src, ThumbnailSize::Small, &meta, &out_dir)
        .unwrap();
    assert!(
        p1.is_absolute(),
        "returned path must be absolute, got {}",
        p1.display()
    );
    assert!(p1.exists(), "thumbnail file must exist on disk");
    let expected_name = format!("thumb_{id}_small.jpg");
    assert_eq!(
        p1.file_name().and_then(|s| s.to_str()),
        Some(expected_name.as_str()),
        "unexpected thumbnail file name"
    );

    // 二次调用：磁盘命中，mtime 不变（未重新生成）
    let before = std::fs::metadata(&p1).unwrap().modified().unwrap();
    let p2 = gen
        .get_or_generate_file(id, &src, ThumbnailSize::Small, &meta, &out_dir)
        .unwrap();
    assert_eq!(p1, p2);
    let after = std::fs::metadata(&p2).unwrap().modified().unwrap();
    assert_eq!(before, after, "disk cache hit must not regenerate the file");

    // 落盘内容可正常解码（JPEG 有效）；resize 保持纵横比，8x4 → 64x32
    let decoded = image::open(&p1).unwrap();
    assert_eq!(decoded.dimensions(), (64, 32));
}

/// 生成链应用 EXIF 方向：8x4 左红右蓝 + Rotate90（EXIF 6）→ 旋转后
/// 4x8 的上半为红（垂直分界），resize 到 16x16 后顶部行应为红、底部为蓝。
#[test]
fn test_generate_applies_orientation() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("rotated.jpg");
    std::fs::write(&src, jpeg_with_exif_orientation(8, 4, 1)).unwrap();

    let gen = ThumbnailGenerator::new(ThumbnailCache::new(10));
    let id = Uuid::new_v4();
    let mut meta = MetaDataBag::default();
    meta.orientation = Orientation::Rotate90;
    let out_dir = dir.path().join("thumbs");
    let p = gen
        .get_or_generate_file(id, &src, ThumbnailSize::Tiny, &meta, &out_dir)
        .unwrap();
    let decoded = image::open(&p).unwrap();
    // 4x8 保持纵横比缩放进 16x16 盒子 → 8x16
    assert_eq!(decoded.dimensions(), (8, 16));
    let is_red = |decoded: &image::DynamicImage, x: u32, y: u32| -> bool {
        let px = decoded.get_pixel(x, y);
        px[0] > 200 && px[2] < 100
    };
    let is_blue = |decoded: &image::DynamicImage, x: u32, y: u32| -> bool {
        let px = decoded.get_pixel(x, y);
        px[2] > 200 && px[0] < 100
    };
    // Rotate90 应用后：8x4 左红右蓝 → 4x8 上红下蓝 → 8x16 顶部红、底部蓝
    assert!(
        is_red(&decoded, 3, 2),
        "top rows must be red after orientation applied"
    );
    assert!(
        is_blue(&decoded, 3, 13),
        "bottom rows must be blue after orientation applied"
    );

    // 对照组（Identity）：左红右蓝水平分界——验证测试自身可区分两种结果
    let src2 = dir.path().join("plain.jpg");
    std::fs::write(&src2, jpeg_with_exif_orientation(8, 4, 1)).unwrap();
    let p2 = gen
        .get_or_generate_file(
            Uuid::new_v4(),
            &src2,
            ThumbnailSize::Tiny,
            &MetaDataBag::default(),
            &out_dir,
        )
        .unwrap();
    let decoded2 = image::open(&p2).unwrap();
    assert_eq!(decoded2.dimensions(), (16, 8));
    assert!(is_red(&decoded2, 3, 4), "identity: left should stay red");
    assert!(
        is_blue(&decoded2, 12, 4),
        "identity: right should stay blue"
    );
}

/// 解码失败（文件不存在）→ 返回 Err（由命令层做逐文件隔离）。
#[test]
fn test_generate_file_decode_error() {
    let dir = tempfile::tempdir().unwrap();
    let gen = ThumbnailGenerator::new(ThumbnailCache::new(10));
    let err = gen
        .get_or_generate_file(
            Uuid::new_v4(),
            Path::new("/definitely/not/exists.jpg"),
            ThumbnailSize::Small,
            &MetaDataBag::default(),
            &dir.path().join("thumbs"),
        )
        .unwrap_err();
    match err {
        imgcore_thumb::ThumbError::Decode(_) | imgcore_thumb::ThumbError::Io(_) => {}
        other => panic!("expected decode/io error, got {other}"),
    }
}

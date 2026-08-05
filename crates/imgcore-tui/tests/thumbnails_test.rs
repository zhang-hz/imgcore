//! P1-A files_thumbnails 契约回归测试（审计 F05/F06/F14/F24/F21）。
//!
//! 覆盖：
//! - 契约形状：返回 `{file_id, path, error}`，path 为可直接 convertFileSrc
//!   的缩略图绝对路径（非全像素 serde）
//! - 逐文件错误隔离：单文件解码失败/图库缺失只标记该条，其余正常返回
//! - 缩略图真实落盘（磁盘缓存目录内），二次请求命中磁盘缓存
//! - EXIF 方向经 read_orientation → 生成链端到端生效

#![cfg(feature = "tauri-backend")]

use image::GenericImageView;
use imgcore_thumb::ThumbnailSize;
use imgcore_tui::commands::files::thumbnails_for_ids;
use imgcore_tui::AppStateHandle;
use std::sync::Arc;
use tempfile::tempdir;
use uuid::Uuid;

/// 构造测试用 AppStateWrapper（临时目录保证 state.json 落盘路径合法）。
fn test_wrapper() -> (imgcore_tui::AppStateWrapper, tempfile::TempDir) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("state.json");
    let handle = AppStateHandle::new(path);
    (imgcore_tui::AppStateWrapper(Arc::new(handle)), dir)
}

/// 构造带 EXIF Orientation 标签（值 1-8）的 JPEG：先用 image crate 编码
/// 一张 8x4 左红右蓝图片，再把手工构造的最小 EXIF APP1 段（TIFF
/// LittleEndian，仅 Orientation SHORT 条目）插入 SOI 之后。
fn jpeg_with_exif_orientation(orientation: u16) -> Vec<u8> {
    let rgb = image::RgbImage::from_fn(8, 4, |x, _y| {
        if x < 4 {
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

/// F05/F06：返回前端契约形状——每条 `{file_id, path: Some, error: None}`，
/// path 是已存在的绝对路径（可直接 convertFileSrc），不是全像素数据。
#[tokio::test]
async fn thumbnails_return_contract_shape() {
    let (wrapper, dir) = test_wrapper();
    let src = dir.path().join("photo.jpg");
    std::fs::write(&src, jpeg_with_exif_orientation(1)).unwrap();
    let id = {
        let mut state = wrapper.0.state.write();
        state.library.add_path(src.to_str().unwrap())
    };
    let out_dir = dir.path().join("thumb_cache");

    let items = thumbnails_for_ids(&wrapper.0, &[id], ThumbnailSize::Small, out_dir.clone()).await;
    assert_eq!(items.len(), 1, "response must align 1:1 with request ids");
    let item = &items[0];
    assert_eq!(item.file_id, id);
    assert!(
        item.error.is_none(),
        "expected success, got {:?}",
        item.error
    );
    let path = item.path.clone().expect("successful item must have a path");
    let pb = std::path::PathBuf::from(&path);
    assert!(pb.is_absolute(), "path must be absolute, got {path}");
    assert!(pb.exists(), "thumbnail must exist on disk: {path}");
    // 落盘文件是有效 JPEG（非全像素 JSON）且尺寸与源一致（8x4 → 16x8@Tiny 保持纵横比）
    let decoded = image::open(&pb).expect("thumbnail must decode as an image");
    assert_eq!(decoded.dimensions(), (64, 32), "small=64 保持纵横比 8x4");
    // path 必须在 out_dir 内（asset 协议作用域内可加载）
    assert!(
        pb.starts_with(&out_dir),
        "thumbnail must live in the cache dir, got {path}"
    );

    // 二次请求：命中磁盘缓存，仍正常返回同路径
    let again = thumbnails_for_ids(&wrapper.0, &[id], ThumbnailSize::Small, out_dir.clone()).await;
    assert_eq!(again[0].path.as_deref(), Some(path.as_str()));
}

/// F14：逐文件错误隔离——图库缺失 + 解码失败的文件只标记该条，
/// 其余正常文件照常返回；命令整体不报错。
#[tokio::test]
async fn thumbnails_per_file_error_isolation() {
    let (wrapper, dir) = test_wrapper();
    // 正常文件
    let good = dir.path().join("good.jpg");
    std::fs::write(&good, jpeg_with_exif_orientation(1)).unwrap();
    let good_id = {
        let mut state = wrapper.0.state.write();
        state.library.add_path(good.to_str().unwrap())
    };
    // 图库条目存在但源文件已删除（解码失败）
    let ghost_path = dir.path().join("ghost.jpg");
    std::fs::write(&ghost_path, jpeg_with_exif_orientation(1)).unwrap();
    let ghost_id = {
        let mut state = wrapper.0.state.write();
        state.library.add_path(ghost_path.to_str().unwrap())
    };
    std::fs::remove_file(&ghost_path).unwrap();
    // 图库中完全不存在的 id
    let missing_id = Uuid::new_v4();

    let items = thumbnails_for_ids(
        &wrapper.0,
        &[good_id, ghost_id, missing_id],
        ThumbnailSize::Small,
        dir.path().join("thumb_cache"),
    )
    .await;

    assert_eq!(items.len(), 3, "must return one entry per request id");
    // 正常文件成功
    assert_eq!(items[0].file_id, good_id);
    assert!(items[0].path.is_some(), "good file must succeed");
    assert!(items[0].error.is_none());
    // 解码失败：error 非空、path 为 None，但不影响其他条目
    assert_eq!(items[1].file_id, ghost_id);
    assert!(items[1].path.is_none());
    assert!(
        items[1].error.is_some(),
        "ghost file must be marked with error"
    );
    // 图库缺失：同样标记失败
    assert_eq!(items[2].file_id, missing_id);
    assert!(items[2].path.is_none());
    assert!(items[2].error.is_some());
}

/// F21：EXIF 方向端到端——orientation=6（Rotate90）的照片生成的缩略图
/// 为"上红下蓝"（旋转后），普通照片为"左红右蓝"。
#[tokio::test]
async fn thumbnails_apply_exif_orientation_end_to_end() {
    let (wrapper, dir) = test_wrapper();
    let portrait = dir.path().join("portrait.jpg");
    std::fs::write(&portrait, jpeg_with_exif_orientation(6)).unwrap();
    let portrait_id = {
        let mut state = wrapper.0.state.write();
        state.library.add_path(portrait.to_str().unwrap())
    };
    let landscape = dir.path().join("landscape.jpg");
    std::fs::write(&landscape, jpeg_with_exif_orientation(1)).unwrap();
    let landscape_id = {
        let mut state = wrapper.0.state.write();
        state.library.add_path(landscape.to_str().unwrap())
    };

    let items = thumbnails_for_ids(
        &wrapper.0,
        &[portrait_id, landscape_id],
        ThumbnailSize::Tiny,
        dir.path().join("thumb_cache"),
    )
    .await;
    let portrait_path = items[0].path.clone().expect("portrait must succeed");
    let landscape_path = items[1].path.clone().expect("landscape must succeed");

    let is_red = |img: &image::DynamicImage, x: u32, y: u32| -> bool {
        let px = img.get_pixel(x, y);
        px[0] > 200 && px[2] < 100
    };
    let is_blue = |img: &image::DynamicImage, x: u32, y: u32| -> bool {
        let px = img.get_pixel(x, y);
        px[2] > 200 && px[0] < 100
    };
    // Rotate90 应用后：上红下蓝（8x4 → 4x8 → Tiny 16 盒子 → 8x16）
    let rotated = image::open(&portrait_path).unwrap();
    assert_eq!(rotated.dimensions(), (8, 16));
    assert!(
        is_red(&rotated, 3, 2),
        "portrait thumbnail: top must be red"
    );
    assert!(
        is_blue(&rotated, 3, 13),
        "portrait thumbnail: bottom must be blue"
    );
    // Identity：左红右蓝（8x4 → 16x8）
    let plain = image::open(&landscape_path).unwrap();
    assert_eq!(plain.dimensions(), (16, 8));
    assert!(
        is_red(&plain, 3, 4),
        "landscape thumbnail: left must be red"
    );
    assert!(
        is_blue(&plain, 12, 4),
        "landscape thumbnail: right must be blue"
    );
}

/// 磁盘缓存目录缺失时自动创建（生成链路不因目录不存在失败）。
#[tokio::test]
async fn thumbnails_creates_cache_dir() {
    let (wrapper, dir) = test_wrapper();
    let src = dir.path().join("photo.jpg");
    std::fs::write(&src, jpeg_with_exif_orientation(1)).unwrap();
    let id = {
        let mut state = wrapper.0.state.write();
        state.library.add_path(src.to_str().unwrap())
    };
    let out_dir = dir.path().join("nested").join("thumb_cache");
    let items = thumbnails_for_ids(&wrapper.0, &[id], ThumbnailSize::Small, out_dir.clone()).await;
    assert!(items[0].path.is_some(), "must auto-create cache dir");
    assert!(out_dir.is_dir(), "cache dir must exist after call");
}

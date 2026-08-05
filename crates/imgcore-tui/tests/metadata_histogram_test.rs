//! P1-D metadata/histogram 实装回归测试。
//!
//! 覆盖审计发现：
//! - F14/F33 files_metadata 恒返回 image_info=None/exif 全 None/gps=None——
//!   本测试验证真实读取 EXIF/GPS/图片尺寸（夹具含完整 EXIF + GPS）
//! - F06/F09/F27 files_histogram 恒返回 256 个 0 的 stub、bins 参数缺失——
//!   本测试验证真实直方图统计与 bins 参数（范围校验）
//!
//! 测试直接驱动与 tauri::State 解耦的核心逻辑（metadata_for_id /
//! histogram_for_id / compute_histogram），不依赖完整 Tauri 运行时。

#![cfg(feature = "tauri-backend")]

use imgcore_tui::commands::files::{
    add_paths_to_library, compute_histogram, histogram_for_id, metadata_for_id,
};
use imgcore_tui::AppStateHandle;
use std::path::Path;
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

/// 把文件加入图库，返回其 id（真实 size/mtime，P0-B 已修）。
fn add_file(wrapper: &imgcore_tui::AppStateWrapper, path: &Path) -> Uuid {
    let entries = add_paths_to_library(wrapper, &[path.display().to_string()]).unwrap();
    entries[0].id
}

// ============================================================================
// 夹具构造：完整 EXIF（相机/曝光/日期/GPS）JPEG
// ============================================================================

/// 构造带完整 EXIF 的 JPEG（16x8 底图）：image crate 编码后，在 SOI 之后
/// 插入手工构造的 EXIF APP1 段（TIFF Little-Endian，与 imgcore-io exif.rs
/// 单测同构）。
fn jpeg_with_full_exif() -> Vec<u8> {
    let rgb = image::RgbImage::from_fn(16, 8, |x, y| {
        image::Rgb([(x * 16) as u8, (y * 32) as u8, 128])
    });
    let mut base = Vec::new();
    rgb.write_to(
        &mut std::io::Cursor::new(&mut base),
        image::ImageFormat::Jpeg,
    )
    .unwrap();
    let mut app1 = Vec::new();
    app1.extend_from_slice(b"Exif\x00\x00");
    app1.extend_from_slice(&build_full_exif_tiff());
    let seg_len = (app1.len() + 2) as u16;
    let mut out = Vec::new();
    out.extend_from_slice(&[0xFF, 0xD8]); // SOI
    out.extend_from_slice(&[0xFF, 0xE1]); // APP1
    out.extend_from_slice(&seg_len.to_be_bytes());
    out.extend_from_slice(&app1);
    out.extend_from_slice(&base[2..]);
    out
}

/// 手工构造完整 EXIF TIFF（Little-Endian）：IFD0 含相机标签，经
/// ExifIFDPointer 挂曝光子 IFD、经 GPSInfoIFDPointer 挂 GPS 子 IFD。
/// 布局与真实照片一致——kamadak 按 (In, Tag) 查表，Tag 携带上下文
/// （Tiff/Exif/Gps），EXIF 上下文标签必须位于 Exif 子 IFD 才能命中
/// `Tag::DateTimeOriginal` 等常量。偏移全部由游标推进计算。
fn build_full_exif_tiff() -> Vec<u8> {
    /// 单条 IFD 条目。payload 长度 >4 时外置到 IFD 数据区，否则内联。
    struct Entry {
        tag: u16,
        typ: u16,
        count: u32,
        payload: Vec<u8>,
    }
    let ascii = |s: &str| {
        let mut v = s.as_bytes().to_vec();
        v.push(0);
        v
    };
    let rational = |num: u32, den: u32| {
        let mut v = Vec::with_capacity(8);
        v.extend_from_slice(&num.to_le_bytes());
        v.extend_from_slice(&den.to_le_bytes());
        v
    };
    let rationals = |parts: &[(u32, u32)]| {
        let mut v = Vec::new();
        for (n, d) in parts {
            v.extend_from_slice(&rational(*n, *d));
        }
        v
    };

    let mut ifd0: Vec<Entry> = vec![
        Entry {
            tag: 0x010F,
            typ: 2,
            count: 6,
            payload: ascii("Canon"),
        },
        Entry {
            tag: 0x0110,
            typ: 2,
            count: 7,
            payload: ascii("EOS R5"),
        }, // 6 字符 + NUL
        Entry {
            tag: 0x8769,
            typ: 4,
            count: 1,
            payload: vec![],
        }, // Exif 指针（回填）
        Entry {
            tag: 0x8825,
            typ: 4,
            count: 1,
            payload: vec![],
        }, // GPS 指针（回填）
    ];
    // Exif 子 IFD：曝光/日期/镜头标签（kamadak 上下文 Context::Exif）
    let mut exif_ifd: Vec<Entry> = vec![
        Entry {
            tag: 0x9003,
            typ: 2,
            count: 20,
            payload: ascii("2024:01:15 10:30:00"),
        },
        Entry {
            tag: 0x829A,
            typ: 5,
            count: 1,
            payload: rational(1, 125),
        },
        Entry {
            tag: 0x829D,
            typ: 5,
            count: 1,
            payload: rational(28, 10),
        },
        Entry {
            tag: 0x920A,
            typ: 5,
            count: 1,
            payload: rational(50, 1),
        },
        Entry {
            tag: 0x8827,
            typ: 3,
            count: 1,
            payload: vec![0x80, 0x02, 0, 0], // 640
        },
        Entry {
            tag: 0xA434,
            typ: 2,
            count: 16,
            payload: ascii("RF50mm F1.8 STM"),
        },
    ];
    let mut gps: Vec<Entry> = vec![
        Entry {
            tag: 0x0001,
            typ: 2,
            count: 2,
            payload: ascii("N"),
        },
        Entry {
            tag: 0x0002,
            typ: 5,
            count: 3,
            payload: rationals(&[(48, 1), (51, 1), (29, 1)]),
        },
        Entry {
            tag: 0x0003,
            typ: 2,
            count: 2,
            payload: ascii("W"),
        },
        Entry {
            tag: 0x0004,
            typ: 5,
            count: 3,
            payload: rationals(&[(73, 1), (58, 1), (0, 1)]),
        },
        Entry {
            tag: 0x0005,
            typ: 1,
            count: 1,
            payload: vec![0, 0, 0, 0],
        },
        Entry {
            tag: 0x0006,
            typ: 5,
            count: 1,
            payload: rational(1234, 10), // 123.4m
        },
    ];

    /// 写一个 IFD（头部 + 条目 + next=0 + 数据区），返回 IFD 起始偏移。
    fn write_ifd(buf: &mut Vec<u8>, entries: &mut [Entry]) -> u32 {
        let start = buf.len() as u32;
        buf.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        let slots: Vec<u32> = (0..entries.len())
            .map(|_| {
                let p = buf.len() as u32;
                buf.extend_from_slice(&[0u8; 12]);
                p
            })
            .collect();
        buf.extend_from_slice(&0u32.to_le_bytes()); // next IFD = 0
        for (entry, slot) in entries.iter_mut().zip(slots) {
            let s = slot as usize;
            buf[s..s + 2].copy_from_slice(&entry.tag.to_le_bytes());
            buf[s + 2..s + 4].copy_from_slice(&entry.typ.to_le_bytes());
            buf[s + 4..s + 8].copy_from_slice(&entry.count.to_le_bytes());
            if entry.payload.len() <= 4 {
                let mut v = entry.payload.clone();
                v.resize(4, 0);
                buf[s + 8..s + 12].copy_from_slice(&v);
            } else {
                let off = buf.len() as u32;
                buf.extend_from_slice(&entry.payload);
                buf[s + 8..s + 12].copy_from_slice(&off.to_le_bytes());
            }
            entry.payload = Vec::new();
        }
        start
    }

    let mut buf = Vec::new();
    buf.extend_from_slice(b"II*\0");
    buf.extend_from_slice(&8u32.to_le_bytes());
    let ifd0_off = write_ifd(&mut buf, &mut ifd0);
    assert_eq!(ifd0_off, 8);
    let exif_off = write_ifd(&mut buf, &mut exif_ifd);
    let gps_off = write_ifd(&mut buf, &mut gps);
    // 回填 ExifIFDPointer（IFD0 第 3 条）与 GPSInfoIFDPointer（第 4 条）：
    // 值槽 = 10（条目区起点）+ 条目序号*12 + 8（值槽偏移）
    buf[10 + 2 * 12 + 8..10 + 2 * 12 + 12].copy_from_slice(&exif_off.to_le_bytes());
    buf[10 + 3 * 12 + 8..10 + 3 * 12 + 12].copy_from_slice(&gps_off.to_le_bytes());
    buf
}

// ============================================================================
// files_metadata：真实 EXIF / GPS / 图片尺寸
// ============================================================================

/// F14/F33：files_metadata 返回真实 EXIF 摘要、GPS 坐标、图片尺寸，
/// size/mtime 来自 fs::metadata 实时值，rating/tags 透传图库状态。
#[tokio::test]
async fn metadata_reads_real_exif_gps_and_image_info() {
    let (wrapper, dir) = test_wrapper();
    let p = dir.path().join("full.jpg");
    std::fs::write(&p, jpeg_with_full_exif()).unwrap();
    let id = add_file(&wrapper, &p);
    {
        // 预设 rating/标签，验证透传
        let mut state = wrapper.0.state.write();
        let f = state.library.file_mut(id).unwrap();
        f.rating = Some(4);
        f.tags = vec!["landscape".to_string()];
    }

    let resp = metadata_for_id(&wrapper, id).await.unwrap();
    assert_eq!(resp.file_id, id);
    assert_eq!(resp.path, p.canonicalize().unwrap().display().to_string());
    assert_eq!(resp.size, p.metadata().unwrap().len(), "size 应为实时值");
    assert!(resp.mtime > 0, "mtime 应为真实时间戳");

    // 图片信息（解码头）
    let info = resp.image_info.expect("JPEG 头信息应可读取");
    assert_eq!(info.width, 16);
    assert_eq!(info.height, 8);
    assert_eq!(info.format, "JPEG");
    assert_eq!(info.bit_depth, 8);
    assert_eq!(info.color_space, "sRGB");

    // EXIF 摘要
    assert_eq!(resp.exif.camera_make.as_deref(), Some("Canon"));
    assert_eq!(resp.exif.camera_model.as_deref(), Some("EOS R5"));
    assert_eq!(resp.exif.lens.as_deref(), Some("RF50mm F1.8 STM"));
    assert_eq!(resp.exif.focal_length.as_deref(), Some("50mm"));
    assert_eq!(resp.exif.aperture.as_deref(), Some("f/2.8"));
    assert_eq!(resp.exif.shutter_speed.as_deref(), Some("1/125s"));
    assert_eq!(resp.exif.iso, Some(640));
    assert_eq!(resp.exif.date_taken, Some(1705314600)); // 2024-01-15 10:30:00 UTC

    // GPS（48°51'29"N / 73°58'0"W / 123.4m）
    let gps = resp.gps.expect("GPS 应可读取");
    assert!((gps.latitude - 48.85806).abs() < 0.001);
    assert!((gps.longitude + 73.96667).abs() < 0.001);
    assert!((gps.altitude.unwrap() - 123.4).abs() < 1e-9);

    // rating/tags 透传
    assert_eq!(resp.rating, Some(4));
    assert_eq!(resp.tags, vec!["landscape"]);
}

/// F14/F33：无 EXIF 的图片——exif 全 None、gps None（非假值），
/// 但 image_info 照常返回（PNG 头信息可读）。
#[tokio::test]
async fn metadata_plain_png_keeps_missing_fields_none() {
    let (wrapper, dir) = test_wrapper();
    let p = dir.path().join("plain.png");
    let img = image::RgbImage::from_fn(16, 8, |x, y| image::Rgb([x as u8, y as u8, 0]));
    let mut file = std::fs::File::create(&p).unwrap();
    img.write_to(&mut file, image::ImageFormat::Png).unwrap();
    let id = add_file(&wrapper, &p);

    let resp = metadata_for_id(&wrapper, id).await.unwrap();
    assert_eq!(resp.exif.camera_make, None);
    assert_eq!(resp.exif.iso, None);
    assert_eq!(resp.exif.date_taken, None);
    assert!(resp.gps.is_none(), "无 GPS 应保持 None 而非假值");
    let info = resp.image_info.expect("PNG 头信息应可读取");
    assert_eq!(info.width, 16);
    assert_eq!(info.height, 8);
    assert_eq!(info.format, "PNG");
    assert_eq!(info.bit_depth, 8);
}

/// F14：文件在导入后被外部删除——files_metadata 返回明确错误（file_not_found），
/// 而非返回缓存中的旧 size/mtime。
#[tokio::test]
async fn metadata_missing_file_returns_error() {
    let (wrapper, dir) = test_wrapper();
    let p = dir.path().join("gone.jpg");
    std::fs::write(&p, jpeg_with_full_exif()).unwrap();
    let id = add_file(&wrapper, &p);
    std::fs::remove_file(&p).unwrap();

    let err = metadata_for_id(&wrapper, id)
        .await
        .expect_err("已删除文件必须报错");
    assert_eq!(err.code, "file_not_found");
}

/// 图库中不存在的 id → file_not_found。
#[tokio::test]
async fn metadata_unknown_id_returns_error() {
    let (wrapper, _dir) = test_wrapper();
    let err = metadata_for_id(&wrapper, Uuid::new_v4())
        .await
        .expect_err("未知 id 必须报错");
    assert_eq!(err.code, "file_not_found");
}

// ============================================================================
// files_histogram：真实统计 + bins 参数
// ============================================================================

/// 2x2 PNG（无损，值精确）：(0,0,0) (255,255,255) (128,128,128) (255,0,0)。
/// 期望 bins=256：r[0]=1, r[128]=1, r[255]=2；g[0]=2, g[128]=1, g[255]=1；
/// b[0]=2（黑+红）, b[128]=1, b[255]=1；luminance[0]=1, [54]=1（纯红
/// Rec.709 加权 2126*255/10000=54.2→54）, [128]=1, [255]=1；总数各 4。
fn known_pixels_png(dir: &tempfile::TempDir) -> std::path::PathBuf {
    let p = dir.path().join("known.png");
    let mut img = image::RgbImage::new(2, 2);
    img.put_pixel(0, 0, image::Rgb([0, 0, 0]));
    img.put_pixel(1, 0, image::Rgb([255, 255, 255]));
    img.put_pixel(0, 1, image::Rgb([128, 128, 128]));
    img.put_pixel(1, 1, image::Rgb([255, 0, 0]));
    let mut file = std::fs::File::create(&p).unwrap();
    img.write_to(&mut file, image::ImageFormat::Png).unwrap();
    p
}

/// F06/F27：histogram_for_id 返回真实统计（不再是全零 stub），形状
/// {r,g,b,luminance,bins}。
#[tokio::test]
async fn histogram_computes_real_data() {
    let (wrapper, dir) = test_wrapper();
    let p = known_pixels_png(&dir);
    let id = add_file(&wrapper, &p);

    let resp = histogram_for_id(&wrapper, id, 256).await.unwrap();
    assert_eq!(resp.bins, 256);
    assert_eq!(resp.r.len(), 256);
    assert_eq!(resp.g.len(), 256);
    assert_eq!(resp.b.len(), 256);
    assert_eq!(resp.luminance.len(), 256);
    assert_eq!(resp.r[0], 1);
    assert_eq!(resp.r[128], 1);
    assert_eq!(resp.r[255], 2);
    assert_eq!(resp.g[0], 2);
    assert_eq!(resp.g[128], 1);
    assert_eq!(resp.g[255], 1);
    assert_eq!(resp.b[0], 2);
    assert_eq!(resp.b[128], 1);
    assert_eq!(resp.b[255], 1);
    // Rec.709：纯红亮度 = 2126*255/10000 ≈ 54
    assert_eq!(resp.luminance[0], 1);
    assert_eq!(resp.luminance[54], 1);
    assert_eq!(resp.luminance[128], 1);
    assert_eq!(resp.luminance[255], 1);
    let sum: u32 = resp.r.iter().sum();
    assert_eq!(sum, 4, "像素总数守恒");
}

/// F06/F27：bins 参数生效——桶数随参数变化，映射按 (v*(bins-1))/255。
#[tokio::test]
async fn histogram_respects_bins_parameter() {
    let (wrapper, dir) = test_wrapper();
    let p = known_pixels_png(&dir);
    let id = add_file(&wrapper, &p);

    let resp = histogram_for_id(&wrapper, id, 16).await.unwrap();
    assert_eq!(resp.bins, 16);
    assert_eq!(resp.r.len(), 16);
    assert_eq!(resp.g.len(), 16);
    assert_eq!(resp.b.len(), 16);
    assert_eq!(resp.luminance.len(), 16);
    // 桶索引 = v*15/255：0→0, 64→3, 128→7, 255→15
    assert_eq!(resp.r[0], 1);
    assert_eq!(resp.r[7], 1);
    assert_eq!(resp.r[15], 2);
    let sum: u32 = resp.r.iter().sum();
    assert_eq!(sum, 4);

    // 边界合法值（16 与 1024）
    assert_eq!(
        histogram_for_id(&wrapper, id, 1024).await.unwrap().bins,
        1024
    );
}

/// F06：bins 非法值明确拒绝（范围 [16, 1024]）。
#[tokio::test]
async fn histogram_rejects_invalid_bins() {
    let (wrapper, dir) = test_wrapper();
    let p = known_pixels_png(&dir);
    let id = add_file(&wrapper, &p);

    for bad in [0u32, 8, 15, 1025, 4096] {
        let err = histogram_for_id(&wrapper, id, bad)
            .await
            .expect_err("非法 bins 必须拒绝");
        assert_eq!(err.code, "invalid_param", "bins={bad}: {err:?}");
    }
}

/// 损坏文件 → decode_error（不再静默返回全零）。
#[tokio::test]
async fn histogram_corrupt_file_returns_error() {
    let (wrapper, dir) = test_wrapper();
    let p = dir.path().join("corrupt.jpg");
    std::fs::write(&p, b"this is not a real image at all").unwrap();
    let id = add_file(&wrapper, &p);

    let err = histogram_for_id(&wrapper, id, 256)
        .await
        .expect_err("损坏文件必须报错");
    assert_eq!(err.code, "decode_error");
}

/// 图库中不存在的 id / 已删除文件 → 明确错误。
#[tokio::test]
async fn histogram_missing_file_returns_error() {
    let (wrapper, dir) = test_wrapper();
    let p = dir.path().join("gone.png");
    std::fs::write(&p, b"x").unwrap();
    let id = add_file(&wrapper, &p);
    std::fs::remove_file(&p).unwrap();

    let err = histogram_for_id(&wrapper, id, 256)
        .await
        .expect_err("已删除文件必须报错");
    assert_eq!(err.code, "file_not_found");

    let err = histogram_for_id(&wrapper, Uuid::new_v4(), 256)
        .await
        .expect_err("未知 id 必须报错");
    assert_eq!(err.code, "file_not_found");
}

/// compute_histogram 纯函数（无图库依赖）：解码 + Rec.709 亮度统计。
#[test]
fn compute_histogram_pure_function() {
    let dir = tempdir().unwrap();
    let p = known_pixels_png(&dir);
    let (r, g, b, luma) = compute_histogram(&p, 256).unwrap();
    assert_eq!(r[255], 2);
    assert_eq!(g[0], 2);
    assert_eq!(b[0], 2);
    assert_eq!(luma[54], 1, "纯红亮度应落在 54 桶（Rec.709 加权）");
}

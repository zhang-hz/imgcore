use imgcore_buffer::Orientation;
use imgcore_meta::{ExifData, ExifValue, MetaDataBag};
use std::path::Path;

use crate::IoResult;

/// Read EXIF data from a JPEG/RAW file.
pub fn read_exif(path: &Path) -> IoResult<ExifData> {
    use exif::Reader;

    let file = std::fs::File::open(path)?;
    let mut buf = std::io::BufReader::new(file);
    let exif = Reader::new()
        .read_from_container(&mut buf)
        .map_err(|e| crate::IoError::Decode {
            format: "exif",
            reason: e.to_string(),
        })?;
    let mut data = ExifData::default();
    for field in exif.fields() {
        let name = field.tag.to_string();
        let value = field.display_value().to_string();
        data.tags.insert(name, ExifValue::Text(value));
    }
    Ok(data)
}

/// 读取 EXIF Orientation 标签（值 1-8）并映射为 `imgcore_buffer::Orientation`
/// （审计 F21——竖拍照片缩略图/解码必须应用方向）。
///
/// 无 EXIF、解析失败或值越界时返回 None（PNG 等无 EXIF 格式属正常情况，
/// 不视为错误）。
pub fn read_orientation(path: &Path) -> Option<Orientation> {
    use exif::Reader;

    let file = std::fs::File::open(path).ok()?;
    let mut buf = std::io::BufReader::new(file);
    let exif = Reader::new().read_from_container(&mut buf).ok()?;
    let value = exif
        .get_field(exif::Tag::Orientation, exif::In::PRIMARY)?
        .value
        .get_uint(0)?;
    match value {
        1 => Some(Orientation::Identity),
        2 => Some(Orientation::FlipHorizontal),
        3 => Some(Orientation::Rotate180),
        4 => Some(Orientation::FlipVertical),
        5 => Some(Orientation::Transpose),
        6 => Some(Orientation::Rotate90),
        7 => Some(Orientation::Transverse),
        8 => Some(Orientation::Rotate270),
        _ => None,
    }
}

// ============================================================================
// 面向 files_metadata 的 typed 读取器（审计 F14/F33——EXIF 全 None/GPS 缺失）
// ============================================================================

/// EXIF 摘要（供 files_metadata 返回）。各字段为 Option——缺失保持 None
/// 而非假值。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExifSummaryData {
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub lens: Option<String>,
    pub focal_length: Option<String>,
    pub aperture: Option<String>,
    pub shutter_speed: Option<String>,
    pub iso: Option<u32>,
    pub date_taken: Option<i64>,
}

/// GPS 坐标（由 EXIF GPS IFD 的 DMS 值换算为十进制）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpsData {
    pub latitude: f64,
    pub longitude: f64,
    /// 海拔（米）；EXIF 缺失时为 None
    pub altitude: Option<f64>,
}

/// 图片基本信息（解码头信息，不读全图）。
#[derive(Debug, Clone, PartialEq)]
pub struct ImageInfoData {
    pub width: u32,
    pub height: u32,
    /// 格式名（内容嗅探，如 "JPEG"/"PNG"）
    pub format: String,
    /// 每通道位深（如 8/16）
    pub bit_depth: u8,
    /// 色彩空间描述（如 "sRGB"/"Grayscale"）
    pub color_space: String,
}

/// 打开文件并解析 EXIF（失败返回 None——无 EXIF 属正常情况）。
fn load_exif(path: &Path) -> Option<exif::Exif> {
    let file = std::fs::File::open(path).ok()?;
    let mut buf = std::io::BufReader::new(file);
    exif::Reader::new().read_from_container(&mut buf).ok()
}

/// ASCII 值 → 字符串（多段拼接，剥离尾随 NUL）。
fn ascii_text(value: &exif::Value) -> Option<String> {
    match value {
        exif::Value::Ascii(list) => {
            let mut s = String::new();
            for part in list {
                s.push_str(std::str::from_utf8(part).ok()?);
            }
            let s = s.trim_end_matches('\0').trim().to_string();
            (!s.is_empty()).then_some(s)
        }
        _ => None,
    }
}

/// RATIONAL 值（第 index 个分量）→ f64。
fn rat_f64(value: &exif::Value, index: usize) -> Option<f64> {
    match value {
        exif::Value::Rational(list) => list.get(index).map(|r| r.to_f64()),
        _ => None,
    }
}

/// EXIF 日期字符串（"YYYY:MM:DD HH:MM:SS"）→ Unix 秒。
/// EXIF 规范不携带时区，按 UTC 解释（注释说明，测试据此断言）。
fn parse_exif_datetime(s: &str) -> Option<i64> {
    let s = s.trim();
    let naive = chrono::NaiveDateTime::parse_from_str(s, "%Y:%m:%d %H:%M:%S")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S"))
        .ok()?;
    Some(naive.and_utc().timestamp())
}

/// 焦距显示："50mm" / "50.5mm"。
fn format_focal_length(mm: f64) -> String {
    if (mm - mm.round()).abs() < 0.05 {
        format!("{:.0}mm", mm)
    } else {
        format!("{:.1}mm", mm)
    }
}

/// 光圈显示："f/2.8" / "f/16"。
fn format_aperture(v: f64) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("f/{:.0}", v)
    } else {
        format!("f/{:.1}", v)
    }
}

/// 快门显示："1/125s"（<1s 取整数倒数）/"2.0s"（>=1s）。
fn format_shutter(sec: f64) -> String {
    if sec > 0.0 && sec < 1.0 {
        let recip = 1.0 / sec;
        if (recip - recip.round()).abs() < 0.05 {
            format!("1/{:.0}s", recip)
        } else {
            format!("{:.3}s", sec)
        }
    } else {
        format!("{:.1}s", sec)
    }
}

/// 读取 EXIF 摘要（相机/镜头/曝光/拍摄时间）。
/// 无 EXIF 或解析失败返回 None；个别字段缺失保持 None。
pub fn read_exif_summary(path: &Path) -> Option<ExifSummaryData> {
    use exif::{In, Tag};
    let exif = load_exif(path)?;
    let text = |tag: Tag| -> Option<String> {
        exif.get_field(tag, In::PRIMARY)
            .and_then(|f| ascii_text(&f.value))
    };
    let rational = |tag: Tag| -> Option<f64> {
        exif.get_field(tag, In::PRIMARY)
            .and_then(|f| rat_f64(&f.value, 0))
    };
    Some(ExifSummaryData {
        camera_make: text(Tag::Make),
        camera_model: text(Tag::Model),
        lens: text(Tag::LensModel),
        focal_length: rational(Tag::FocalLength).map(format_focal_length),
        aperture: rational(Tag::FNumber).map(format_aperture),
        shutter_speed: rational(Tag::ExposureTime).map(format_shutter),
        iso: exif
            .get_field(Tag::PhotographicSensitivity, In::PRIMARY)
            .and_then(|f| f.value.get_uint(0)),
        date_taken: text(Tag::DateTimeOriginal).and_then(|s| parse_exif_datetime(&s)),
    })
}

/// 读取 EXIF GPS 坐标（DMS → 十进制；S/W 取负）。
/// GPS 字段缺失或格式异常返回 None——不产生假坐标。
pub fn read_gps(path: &Path) -> Option<GpsData> {
    use exif::{In, Tag};
    let exif = load_exif(path)?;

    /// 单个坐标轴：度分秒 + 参考方向（N/S/E/W）→ 十进制。
    fn dms_axis(exif: &exif::Exif, coord: Tag, direction: Tag) -> Option<f64> {
        let field = exif.get_field(coord, In::PRIMARY)?;
        let deg = rat_f64(&field.value, 0)?;
        let min = rat_f64(&field.value, 1)?;
        let sec = rat_f64(&field.value, 2)?;
        let dir = ascii_text(&exif.get_field(direction, In::PRIMARY)?.value)?;
        let dir = dir.to_uppercase();
        if !matches!(dir.as_str(), "N" | "S" | "E" | "W") {
            return None;
        }
        let mut dec = deg + min / 60.0 + sec / 3600.0;
        if matches!(dir.as_str(), "S" | "W") {
            dec = -dec;
        }
        Some(dec)
    }

    let latitude = dms_axis(&exif, Tag::GPSLatitude, Tag::GPSLatitudeRef)?;
    let longitude = dms_axis(&exif, Tag::GPSLongitude, Tag::GPSLongitudeRef)?;
    let altitude = exif
        .get_field(Tag::GPSAltitude, In::PRIMARY)
        .and_then(|f| rat_f64(&f.value, 0))
        .map(|alt| {
            // GPSAltitudeRef=1 表示海平面以下
            let below = exif
                .get_field(Tag::GPSAltitudeRef, In::PRIMARY)
                .and_then(|f| f.value.get_uint(0))
                .unwrap_or(0)
                == 1;
            if below {
                -alt
            } else {
                alt
            }
        });
    Some(GpsData {
        latitude,
        longitude,
        altitude,
    })
}

/// 读取图片尺寸/位深/色彩空间（仅解码头信息——JPEG SOF、PNG IHDR 等，
/// 不读全图）。无法识别的格式（RAW 等）返回 None——保持诚实而非假值。
#[cfg(feature = "std")]
pub fn read_image_info(path: &Path) -> Option<ImageInfoData> {
    use image::{ColorType, ImageDecoder};
    let mut reader = image::ImageReader::open(path).ok()?;
    reader = reader.with_guessed_format().ok()?;
    let format = reader.format()?;
    let decoder = reader.into_decoder().ok()?;
    let (width, height) = decoder.dimensions();
    let color_type = decoder.color_type();
    // 每通道位深 = 每像素总位数 / 通道数（如 Rgb8 → 24/3 = 8）
    let bit_depth = (color_type.bits_per_pixel() / color_type.channel_count() as u16) as u8;
    // image crate 解码结果按 sRGB 解释（不携带 ICC）；灰度图如实标注
    let color_space = match color_type {
        ColorType::L8 | ColorType::L16 | ColorType::La8 | ColorType::La16 => "Grayscale",
        _ => "sRGB",
    };
    Some(ImageInfoData {
        width,
        height,
        format: format!("{format:?}").to_uppercase(),
        bit_depth,
        color_space: color_space.to_string(),
    })
}

/// Write EXIF data back to a MetaDataBag (for JPEG output).
pub fn write_exif(meta: &mut MetaDataBag, exif: &ExifData) {
    // Only write our known fields
    meta.exif.tags.extend(exif.tags.clone());
}

/// 可写回的 EXIF 文本标签名 → kamadak `Tag` 映射。
///
/// 只收录文本型（ASCII）标签：其 display 值可直接往返写回。
/// 数值/枚举型标签（Orientation、ISO 等）的 display 字符串（如 "Top-left"）
/// 无法还原为原始数值，刻意排除以免写回类型损坏的数据。
fn text_tag_from_name(name: &str) -> Option<exif::Tag> {
    use exif::Tag;
    Some(match name {
        "ImageDescription" => Tag::ImageDescription,
        "Make" => Tag::Make,
        "Model" => Tag::Model,
        "Software" => Tag::Software,
        "DateTime" => Tag::DateTime,
        "Artist" => Tag::Artist,
        "Copyright" => Tag::Copyright,
        "DateTimeOriginal" => Tag::DateTimeOriginal,
        "DateTimeDigitized" => Tag::DateTimeDigitized,
        // kamadak 0.6.1 未收录 Windows XP* 标签常量，未知标签名统一回落
        _ => return None,
    })
}

/// 把 kamadak display 形式的日期（"YYYY-MM-DD HH:MM:SS"）规范化为
/// EXIF 规范的 "YYYY:MM:DD HH:MM:SS"。非日期格式原样返回。
///
/// 往返一致性：read_exif 存的是 display 值（破折号）；写回时若不转回
/// 冒号格式，kamadak 会把它当普通 ASCII（读回带引号且格式漂移）。
fn normalize_datetime_to_exif(s: &str) -> String {
    let bytes = s.as_bytes();
    let is_display_datetime = bytes.len() >= 19
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b' '
        && bytes[13] == b':'
        && bytes[16] == b':'
        && bytes[..4].iter().all(|b| b.is_ascii_digit())
        && bytes[5..7].iter().all(|b| b.is_ascii_digit())
        && bytes[8..10].iter().all(|b| b.is_ascii_digit())
        && bytes[11..13].iter().all(|b| b.is_ascii_digit())
        && bytes[14..16].iter().all(|b| b.is_ascii_digit())
        && bytes[17..19].iter().all(|b| b.is_ascii_digit());
    if !is_display_datetime {
        return s.to_string();
    }
    let mut out = s.to_string();
    // 冒号与破折号均为单字节，索引不漂移
    out.replace_range(4..5, ":");
    out.replace_range(7..8, ":");
    out
}

/// 将 `MetaDataBag` 中的可写 EXIF 标签编码为 TIFF EXIF 数据块
/// （不含 `"Exif\0\0"` 前缀，由容器/编码器负责包裹）。
///
/// 使用 kamadak-exif 的官方 `Writer` 生成标准 TIFF 结构（little-endian）。
/// 无可写标签时返回 `None`。
pub fn build_exif_block(meta: &MetaDataBag) -> Option<Vec<u8>> {
    use exif::experimental::Writer;
    use exif::{Field, In, Tag, Value};

    let mut fields: Vec<Field> = Vec::new();
    for (name, value) in &meta.exif.tags {
        let Some(tag) = text_tag_from_name(name) else {
            continue;
        };
        let ExifValue::Text(s) = value else {
            continue;
        };
        if s.is_empty() {
            continue;
        }
        // 日期型标签写回时转 EXIF 冒号格式，保证读回 display 一致
        let is_datetime_tag = matches!(
            tag,
            Tag::DateTime | Tag::DateTimeOriginal | Tag::DateTimeDigitized
        );
        let bytes = if is_datetime_tag {
            normalize_datetime_to_exif(s).into_bytes()
        } else {
            s.as_bytes().to_vec()
        };
        fields.push(Field {
            tag,
            ifd_num: In::PRIMARY,
            value: Value::Ascii(vec![bytes]),
        });
    }
    if fields.is_empty() {
        return None;
    }
    let mut writer = Writer::new();
    for field in &fields {
        writer.push_field(field);
    }
    let mut buf = std::io::Cursor::new(Vec::new());
    writer.write(&mut buf, true).ok()?;
    Some(buf.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 构造含常用文本标签的 bag。
    fn bag_with_tags() -> MetaDataBag {
        let mut bag = MetaDataBag::new();
        bag.exif
            .tags
            .insert("Make".into(), ExifValue::Text("Canon".into()));
        bag.exif
            .tags
            .insert("Model".into(), ExifValue::Text("EOS R5".into()));
        // 日期用 kamadak display 形式（破折号），与生产 read_exif 一致；
        // 写回时 normalize_datetime_to_exif 转冒号格式，原始字节应还原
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
            .insert("Artist".into(), ExifValue::Text("Test User".into()));
        bag
    }

    /// F21 回归：EXIF 数据块必须可被 kamadak 读回，关键文本字段保留。
    #[test]
    fn exif_block_roundtrip_through_kamadak() {
        let block = build_exif_block(&bag_with_tags()).expect("should build exif block");
        // 数据块为 TIFF 结构（"II*\0" 签名），不含 "Exif\0\0" 前缀
        assert_eq!(&block[0..4], b"II*\0");
        assert!(
            block.len() > 20,
            "TIFF 结构应含 IFD0 条目与数据区，实际 {} 字节",
            block.len()
        );

        // read_raw 直接解析 TIFF 结构（"Exif\0\0" 前缀由容器/编码器负责）
        let exif = exif::Reader::new()
            .read_raw(block.clone())
            .expect("kamadak 应能解析生成的 EXIF 块");
        // 取原始 ASCII 内容（kamadak 的 display_value 会给字符串加引号，
        // 生产 read_exif 亦按 display 存储，此处比较原始字节）
        let get = |name: &str| -> String {
            exif.fields()
                .find(|f| f.tag.to_string() == name)
                .and_then(|f| match &f.value {
                    exif::Value::Ascii(list) => list
                        .first()
                        .map(|s| String::from_utf8_lossy(s).into_owned()),
                    _ => None,
                })
                .unwrap_or_default()
        };
        assert_eq!(get("Make"), "Canon");
        assert_eq!(get("Model"), "EOS R5");
        assert_eq!(get("Artist"), "Test User");
        assert_eq!(get("DateTime"), "2024:01:15 10:30:00");
        assert_eq!(get("DateTimeOriginal"), "2024:01:15 10:30:00");
    }

    /// 无可写标签（空 bag / 仅数值型标签）→ None。
    #[test]
    fn exif_block_empty_when_no_writable_tags() {
        assert!(build_exif_block(&MetaDataBag::new()).is_none());
        let mut bag = MetaDataBag::new();
        // Orientation 是数值型标签（display 值为 "Top-left" 等），不可写回
        bag.exif
            .tags
            .insert("Orientation".into(), ExifValue::Text("Top-left".into()));
        assert!(
            build_exif_block(&bag).is_none(),
            "仅数值型标签不应生成 EXIF 块"
        );
    }

    /// 未知标签名被跳过，但已知标签仍写入。
    #[test]
    fn exif_block_skips_unknown_tags() {
        let mut bag = bag_with_tags();
        bag.exif
            .tags
            .insert("SomeUnknownTag".into(), ExifValue::Text("x".into()));
        let block = build_exif_block(&bag).expect("known tags should be written");
        let exif = exif::Reader::new().read_raw(block).expect("parse ok");
        assert!(
            exif.fields().any(|f| f.tag.to_string() == "Make"),
            "Make 应被写入"
        );
        assert!(
            !exif.fields().any(|f| f.tag.to_string() == "SomeUnknownTag"),
            "未知标签不应被写入"
        );
    }

    // ===== F21 回归：read_orientation 读取真实 EXIF 方向 =====

    /// 构造带 EXIF Orientation 标签（值 1-8）的 JPEG：先用 image crate 编码
    /// 一张图片，再把手工构造的最小 EXIF APP1 段（TIFF LittleEndian，仅
    /// Orientation SHORT 条目）插入 SOI 之后。
    fn jpeg_with_exif_orientation(orientation: u16) -> Vec<u8> {
        let rgb = image::RgbImage::from_fn(8, 4, |_x, _y| image::Rgb([255u8, 0, 0]));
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

    /// 写临时文件（无 tempfile 依赖，用进程唯一名 + 清理）。
    ///
    /// 文件名含自增计数：`read_orientation_maps_exif_values` 与
    /// `read_orientation_none_without_exif` 并行运行时会写同一路径，
    /// 固定路径会让两个测试互相覆盖文件（竞态导致偶发断言失败）。
    fn write_fixture(bytes: &[u8]) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "imgcore_exif_orientation_{}_{}.jpg",
            std::process::id(),
            n
        ));
        std::fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn read_orientation_maps_exif_values() {
        // 值 6 = Rotate90（竖拍手机照最常见）
        let p = write_fixture(&jpeg_with_exif_orientation(6));
        assert_eq!(super::read_orientation(&p), Some(Orientation::Rotate90));
        std::fs::remove_file(&p).ok();

        let p = write_fixture(&jpeg_with_exif_orientation(3));
        assert_eq!(super::read_orientation(&p), Some(Orientation::Rotate180));
        std::fs::remove_file(&p).ok();

        // 值 1 = Identity（显式标注不旋转）
        let p = write_fixture(&jpeg_with_exif_orientation(1));
        assert_eq!(super::read_orientation(&p), Some(Orientation::Identity));
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn read_orientation_none_without_exif() {
        // 无 EXIF 的普通 JPEG → None（PNG 等格式属正常，不报错）
        let rgb = image::RgbImage::from_fn(8, 4, |_x, _y| image::Rgb([0u8, 255, 0]));
        let mut plain = Vec::new();
        rgb.write_to(
            &mut std::io::Cursor::new(&mut plain),
            image::ImageFormat::Jpeg,
        )
        .unwrap();
        let p = write_fixture(&plain);
        assert_eq!(super::read_orientation(&p), None);
        std::fs::remove_file(&p).ok();
    }

    // ===== F14/F33：read_exif_summary / read_gps / read_image_info 实装 =====

    /// 构造带完整 EXIF（相机/曝光/日期/GPS）的 JPEG 夹具：image crate 编码
    /// 底图后，在 SOI 之后插入手工构造的 EXIF APP1 段（TIFF Little-Endian）。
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
            v.push(0); // NUL 结尾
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
            // Make "Canon"
            Entry {
                tag: 0x010F,
                typ: 2,
                count: 6,
                payload: ascii("Canon"),
            },
            // Model "EOS R5"（6 字符 + NUL = 7 字节）
            Entry {
                tag: 0x0110,
                typ: 2,
                count: 7,
                payload: ascii("EOS R5"),
            },
            // ExifIFDPointer（LONG，值由下面回填）
            Entry {
                tag: 0x8769,
                typ: 4,
                count: 1,
                payload: vec![],
            },
            // GPSInfoIFDPointer（LONG，值由下面回填）
            Entry {
                tag: 0x8825,
                typ: 4,
                count: 1,
                payload: vec![],
            },
        ];
        // Exif 子 IFD：曝光/日期/镜头标签（kamadak 上下文 Context::Exif）
        let mut exif_ifd: Vec<Entry> = vec![
            // DateTimeOriginal
            Entry {
                tag: 0x9003,
                typ: 2,
                count: 20,
                payload: ascii("2024:01:15 10:30:00"),
            },
            // ExposureTime 1/125
            Entry {
                tag: 0x829A,
                typ: 5,
                count: 1,
                payload: rational(1, 125),
            },
            // FNumber 28/10 = f/2.8
            Entry {
                tag: 0x829D,
                typ: 5,
                count: 1,
                payload: rational(28, 10),
            },
            // FocalLength 50mm
            Entry {
                tag: 0x920A,
                typ: 5,
                count: 1,
                payload: rational(50, 1),
            },
            // PhotographicSensitivity = 640（SHORT 内联）
            Entry {
                tag: 0x8827,
                typ: 3,
                count: 1,
                payload: vec![0x80, 0x02, 0, 0],
            },
            // LensModel "RF50mm F1.8 STM"（15 字符 + NUL = 16 字节）
            Entry {
                tag: 0xA434,
                typ: 2,
                count: 16,
                payload: ascii("RF50mm F1.8 STM"),
            },
        ];
        let mut gps: Vec<Entry> = vec![
            // GPSLatitudeRef "N"
            Entry {
                tag: 0x0001,
                typ: 2,
                count: 2,
                payload: ascii("N"),
            },
            // GPSLatitude 48°51'29"
            Entry {
                tag: 0x0002,
                typ: 5,
                count: 3,
                payload: rationals(&[(48, 1), (51, 1), (29, 1)]),
            },
            // GPSLongitudeRef "W"
            Entry {
                tag: 0x0003,
                typ: 2,
                count: 2,
                payload: ascii("W"),
            },
            // GPSLongitude 73°58'0"
            Entry {
                tag: 0x0004,
                typ: 5,
                count: 3,
                payload: rationals(&[(73, 1), (58, 1), (0, 1)]),
            },
            // GPSAltitudeRef = 0（海平面上，BYTE 内联）
            Entry {
                tag: 0x0005,
                typ: 1,
                count: 1,
                payload: vec![0, 0, 0, 0],
            },
            // GPSAltitude 1234/10 = 123.4m
            Entry {
                tag: 0x0006,
                typ: 5,
                count: 1,
                payload: rational(1234, 10),
            },
        ];

        /// 写一个 IFD（头部 + 条目 + next=0 + 数据区），返回 IFD 起始偏移。
        /// 外置数据按条目顺序追加，偏移由游标推进自然得出。
        fn write_ifd(buf: &mut Vec<u8>, entries: &mut [Entry]) -> u32 {
            let start = buf.len() as u32;
            buf.extend_from_slice(&(entries.len() as u16).to_le_bytes());
            // 12 字节占位条目，记录值槽位置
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
                    // 内联：左对齐，右补零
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
        buf.extend_from_slice(&8u32.to_le_bytes()); // IFD0 偏移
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

    #[test]
    fn read_exif_summary_fills_all_known_fields() {
        let p = write_fixture(&jpeg_with_full_exif());
        let s = super::read_exif_summary(&p).expect("full EXIF fixture must parse");
        assert_eq!(s.camera_make.as_deref(), Some("Canon"));
        assert_eq!(s.camera_model.as_deref(), Some("EOS R5"));
        assert_eq!(s.lens.as_deref(), Some("RF50mm F1.8 STM"));
        assert_eq!(s.focal_length.as_deref(), Some("50mm"));
        assert_eq!(s.aperture.as_deref(), Some("f/2.8"));
        assert_eq!(s.shutter_speed.as_deref(), Some("1/125s"));
        assert_eq!(s.iso, Some(640));
        // 2024-01-15 10:30:00 UTC = 1705314600
        assert_eq!(s.date_taken, Some(1705314600));
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn read_exif_summary_none_without_exif() {
        let rgb = image::RgbImage::from_fn(8, 4, |_x, _y| image::Rgb([0u8, 0, 255]));
        let mut plain = Vec::new();
        rgb.write_to(
            &mut std::io::Cursor::new(&mut plain),
            image::ImageFormat::Jpeg,
        )
        .unwrap();
        let p = write_fixture(&plain);
        assert_eq!(super::read_exif_summary(&p), None);
        assert_eq!(super::read_gps(&p), None);
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn read_gps_decodes_dms_to_decimal() {
        let p = write_fixture(&jpeg_with_full_exif());
        let g = super::read_gps(&p).expect("GPS fields must parse");
        // 48°51'29" N ≈ 48.85806；73°58'0" W ≈ -73.96667；海拔 123.4m
        assert!(
            (g.latitude - 48.85806).abs() < 0.001,
            "lat = {}",
            g.latitude
        );
        assert!(
            (g.longitude + 73.96667).abs() < 0.001,
            "lon = {}",
            g.longitude
        );
        assert!((g.altitude.unwrap() - 123.4).abs() < 1e-9);
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn read_image_info_reads_header_only() {
        let p = write_fixture(&jpeg_with_full_exif());
        let info = super::read_image_info(&p).expect("JPEG header must parse");
        assert_eq!(info.width, 16);
        assert_eq!(info.height, 8);
        assert_eq!(info.format, "JPEG");
        assert_eq!(info.bit_depth, 8);
        assert_eq!(info.color_space, "sRGB");
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn read_image_info_none_for_unsupported() {
        // 无法识别的内容（非图像）→ None（不产生假值）
        let p = write_fixture(b"this is definitely not an image");
        assert_eq!(super::read_image_info(&p), None);
        std::fs::remove_file(&p).ok();
    }
}

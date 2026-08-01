use crate::{IoError, IoResult};
use std::path::Path;

/// 格式检测器。
///
/// 基于文件魔数(前 16 字节签名)而非扩展名识别图像格式。
pub struct FormatDetector;

impl FormatDetector {
    /// 检测字节流的格式。
    /// 主要魔数表见 spec §5.4。
    pub fn detect(data: &[u8]) -> Option<&'static str> {
        if data.len() < 2 {
            return None;
        }
        // JPEG
        if data[0] == 0xFF && data[1] == 0xD8 && data.len() > 2 && data[2] == 0xFF {
            return Some("jpeg");
        }
        // PNG
        if data.len() >= 8 && &data[0..8] == b"\x89PNG\r\n\x1a\n" {
            return Some("png");
        }
        // WebP (RIFF container)
        if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" {
            return Some("webp");
        }
        // TIFF(le): II*\x00
        if data.len() >= 4 && &data[0..4] == b"II*\x00" {
            // CR2 has "CR" marker at offset 8
            if data.len() >= 10 && &data[8..10] == b"CR" {
                return Some("cr2");
            }
            // DNG 判据（B3 修复）：DNG 规范要求 IFD0 含 DNGVersion tag (0xC612)，
            // 仅凭 "IFD0 count >= 8" 会把普通 TIFF 误判为 DNG（→ LibRawReader 解码
            // 失败）。IFD0 完整落入缓冲区才判定；否则保守回落 tiff。
            if ifd0_has_dng_version(data) {
                return Some("dng");
            }
            // NEF/ARW heuristics（保留原行为：IFD0 count >= 8 且首条目 tag 低字节匹配）
            if data.len() >= 16 && data[8] >= 8 {
                if data[12] == 0x4E || data[12] == 0x01 {
                    // NEF heuristic
                    return Some("nef");
                }
                if data[12] == 0x10 {
                    // Sony ARW heuristic
                    return Some("arw");
                }
            }
            return Some("tiff");
        }
        // TIFF(be): MM\x00*
        if data.len() >= 4 && &data[0..4] == b"MM\x00*" {
            return Some("tiff");
        }
        // RAF (Fuji)
        if data.len() >= 15 && &data[0..15] == b"FUJIFILMCCD-RAW" {
            return Some("raf");
        }
        // JPEG-XL: codestream (0xFF 0x0A)
        if data.len() >= 2 && data[0] == 0xFF && data[1] == 0x0A {
            return Some("jxl");
        }
        // JPEG-XL: container (ISOBMFF-style)
        if data.len() >= 12 && &data[0..12] == b"\x00\x00\x00\x0cJXL \x0d\x0a\x87\x0a" {
            return Some("jxl");
        }
        // AVIF/HEIF (ISOBMFF with ftyp box)
        if data.len() >= 12 && &data[4..8] == b"ftyp" {
            let brand = if data.len() >= 12 {
                &data[8..12]
            } else {
                return None;
            };
            if brand == b"avif" || brand == b"avis" {
                return Some("avif");
            }
            if matches!(
                brand,
                b"mif1" | b"msf1" | b"heic" | b"heix" | b"heim" | b"heis" | b"hevc"
            ) {
                return Some("heif");
            }
        }
        None
    }

    /// 读取文件并检测格式。
    pub async fn detect_file(path: &Path) -> IoResult<Option<String>> {
        use tokio::io::AsyncReadExt;
        let mut file = tokio::fs::File::open(path)
            .await
            .map_err(|e| match e.kind() {
                std::io::ErrorKind::NotFound => IoError::NotFound {
                    path: path.display().to_string(),
                },
                _ => {
                    let os_error = e.raw_os_error();
                    IoError::Io {
                        message: e.to_string(),
                        kind: format!("{:?}", e.kind()),
                        os_error,
                    }
                }
            })?;
        // B3 修复：DNG 判定需要解析 IFD0（DNGVersion tag 检查）—— 16 字节头不够，
        // 读取 4KB 头（单次 syscall）覆盖绝大多数真实文件（IFD0 偏移通常为 8）。
        let mut buf = [0u8; 4096];
        let n = file.read(&mut buf).await?;
        Ok(Self::detect(&buf[..n]).map(|s| s.to_string()))
    }
}

/// TIFF(le) 头中 IFD0 是否含 DNGVersion tag (0xC612)—— DNG 的规范判据。
///
/// IFD0 位置由字节 4..8（little-endian u32 偏移）给出，其结构为
/// entry_count(u16) + N × 12 字节条目（tag u16, type u16, count u32, value u32）。
/// 任一字段超出 `data` 范围即无法确认，返回 false（保守归类为普通 TIFF）。
fn ifd0_has_dng_version(data: &[u8]) -> bool {
    if data.len() < 8 {
        return false;
    }
    let ifd0_offset = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
    if ifd0_offset + 2 > data.len() {
        return false;
    }
    let count = u16::from_le_bytes([data[ifd0_offset], data[ifd0_offset + 1]]) as usize;
    let entries_end = ifd0_offset + 2 + count * 12;
    if entries_end > data.len() {
        return false;
    }
    (0..count).any(|i| {
        let tag = u16::from_le_bytes([
            data[ifd0_offset + 2 + i * 12],
            data[ifd0_offset + 3 + i * 12],
        ]);
        tag == 0xC612
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_jpeg() {
        assert_eq!(
            FormatDetector::detect(&[0xFF, 0xD8, 0xFF, 0xE0]),
            Some("jpeg")
        );
    }

    #[test]
    fn detect_png() {
        assert_eq!(
            FormatDetector::detect(b"\x89PNG\r\n\x1a\n\x00"),
            Some("png")
        );
    }

    #[test]
    fn detect_unknown() {
        assert!(FormatDetector::detect(&[0; 16]).is_none());
    }

    #[test]
    fn detect_empty() {
        assert!(FormatDetector::detect(&[]).is_none());
    }

    #[test]
    fn detect_jxl() {
        assert_eq!(FormatDetector::detect(&[0xFF, 0x0A]), Some("jxl"));
    }

    #[test]
    fn detect_avif() {
        let buf: Vec<u8> = b"\x00\x00\x00\x1cftypavif\x00\x00\x00\x00avif\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00".to_vec();
        assert_eq!(FormatDetector::detect(&buf), Some("avif"));
    }

    #[test]
    fn detect_heic() {
        let buf: Vec<u8> =
            b"\x00\x00\x00\x1cftypheic\x00\x00\x00\x00mif1\x00\x00\x00\x00\x00\x00\x00\x00"
                .to_vec();
        assert_eq!(FormatDetector::detect(&buf), Some("heif"));
    }

    /// 构造 TIFF(le) 头：IFD0 偏移固定为 8，含 `tags` 中的条目（12 字节/条）。
    fn tiff_le_header(tags: &[(u16, u16, u32, u32)]) -> Vec<u8> {
        let mut buf = vec![0u8; 8 + 2 + tags.len() * 12];
        buf[0..4].copy_from_slice(b"II*\x00");
        buf[4..8].copy_from_slice(&8u32.to_le_bytes());
        buf[8..10].copy_from_slice(&(tags.len() as u16).to_le_bytes());
        for (i, &(tag, ty, count, value)) in tags.iter().enumerate() {
            let off = 10 + i * 12;
            buf[off..off + 2].copy_from_slice(&tag.to_le_bytes());
            buf[off + 2..off + 4].copy_from_slice(&ty.to_le_bytes());
            buf[off + 4..off + 8].copy_from_slice(&count.to_le_bytes());
            buf[off + 8..off + 12].copy_from_slice(&value.to_le_bytes());
        }
        buf
    }

    #[test]
    fn detect_dng() {
        // DNG 规范判据：IFD0 含 DNGVersion tag (0xC612, type SHORT, count 4)
        let buf = tiff_le_header(&[(0xC612, 3, 4, 0x00000401)]);
        assert_eq!(FormatDetector::detect(&buf), Some("dng"));
    }

    #[test]
    fn detect_plain_tiff_with_many_ifd0_entries() {
        // B3 回归：普通 TIFF 的 IFD0 条目数 >= 8（如 gradient-1920x1080.tiff 有 10 条）
        // 但无 DNGVersion tag —— 旧启发式误判为 dng 导致 LibRaw 解码失败。
        // 条目构造自真实 fixture 头：ImageWidth(0x0100) LONG=1920, ImageLength(0x0101) LONG=1080…
        let buf = tiff_le_header(&[
            (0x0100, 4, 1, 1920),
            (0x0101, 4, 1, 1080),
            (0x0102, 3, 3, 0),
            (0x0103, 3, 1, 1),
            (0x0106, 3, 1, 2),
            (0x0111, 4, 1, 8),
            (0x0115, 3, 1, 3),
            (0x0116, 4, 1, 1920),
            (0x0117, 4, 1, 1080),
            (0x011A, 5, 1, 0),
        ]);
        assert_eq!(FormatDetector::detect(&buf), Some("tiff"));
    }

    #[test]
    fn detect_tiff_when_ifd0_not_fully_present() {
        // 缓冲区不足（如旧 16 字节头）无法确认 DNGVersion → 保守归类 tiff
        let mut buf = tiff_le_header(&[(0xC612, 3, 4, 0x00000401)]);
        buf.truncate(16);
        assert_eq!(FormatDetector::detect(&buf), Some("tiff"));
    }

    #[test]
    fn detect_raf() {
        assert_eq!(FormatDetector::detect(b"FUJIFILMCCD-RAW"), Some("raf"));
    }

    #[test]
    fn detect_webp() {
        assert_eq!(
            FormatDetector::detect(b"RIFF\x00\x00\x00\x00WEBP"),
            Some("webp")
        );
    }
}

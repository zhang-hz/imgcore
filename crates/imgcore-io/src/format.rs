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
            // DNG has IFD0 count >= 8
            if data.len() >= 10 && data[8] >= 8 {
                // Check for Nikon-specific markers in IFD
                if data.len() >= 16 && (data[12] == 0x4E || data[12] == 0x01) {
                    // NEF heuristic
                    return Some("nef");
                }
                if data.len() >= 16 && data[12] == 0x10 {
                    // Sony ARW heuristic
                    return Some("arw");
                }
                return Some("dng");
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
        let mut buf = [0u8; 16];
        let n = file.read(&mut buf).await?;
        Ok(Self::detect(&buf[..n]).map(|s| s.to_string()))
    }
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

    #[test]
    fn detect_dng() {
        // DNG has II*\x00 with IFD count >= 8
        let mut buf = vec![0u8; 16];
        buf[0..4].copy_from_slice(b"II*\x00");
        buf[8] = 0x10; // IFD0 count high byte
        assert_eq!(FormatDetector::detect(&buf), Some("dng"));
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

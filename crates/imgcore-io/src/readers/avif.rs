use async_trait::async_trait;
use imgcore_buffer::SharedImage;
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;

use crate::readers::heif::decode_heif_file;
use crate::{ImageReader, IoResult};

/// AVIF 图像解码器。
///
/// F21 修复：委托 libheif（与 HEIF 解码共用 `decode_heif_file`）——
/// 旧实现为恒失败存根（"use HEIF reader for AVIF files"）。
pub struct AvifReader;

#[async_trait]
impl ImageReader for AvifReader {
    fn format_name(&self) -> &'static str {
        "avif"
    }

    fn can_read(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_lowercase() == "avif")
            .unwrap_or(false)
    }

    async fn read(&self, path: &Path, _params: &Value) -> IoResult<(SharedImage, MetaDataBag)> {
        let start = std::time::Instant::now();
        tracing::info!(code = "decode_start", path = %path.display(), "decode started");
        let result = decode_heif_file(path, "avif");
        if let Err(e) = &result {
            tracing::error!(code = "decode_error", error = %e, "decode failed");
        } else {
            let duration_ms = start.elapsed().as_millis() as u64;
            tracing::info!(
                code = "decode_done",
                library = "libheif",
                format = "avif",
                duration_ms = duration_ms,
                "decoded in {duration_ms}ms",
            );
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F21 回归：恒失败存根已移除——read 路径不再返回"存根"错误文案。
    #[test]
    fn avif_reader_is_not_the_old_stub() {
        let reader = AvifReader;
        // 不存在的文件应返回真实解码错误（NotFound/Decode），而非存根文案
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let err = rt
            .block_on(reader.read(Path::new("/nonexistent/foo.avif"), &serde_json::json!({})))
            .unwrap_err();
        let msg = err.to_string();
        assert!(
            !msg.contains("use HEIF reader for AVIF files"),
            "存根文案应已移除: {msg}"
        );
    }
}

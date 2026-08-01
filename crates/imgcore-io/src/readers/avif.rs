use async_trait::async_trait;
use imgcore_buffer::SharedImage;
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;

use crate::{ImageReader, IoError, IoResult};

/// AVIF 图像解码器。
///
/// 基于 `dav1d` / `ravif` 生态实现，当前为存根状态，等待 dav1d 集成完成。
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
        let _data = tokio::fs::read(path).await.map_err(|e| {
            tracing::error!(code = "decode_error", error = %e, "decode failed");
            e
        })?;

        // 使用 dav1d-rs 解码 AV1 帧数据，然后解释为 RGB。
        // 由于 dav1d-rs 可能具有复杂的 API，采用更简单的方法：
        // 如果有可用的 `ravif` crate 的解码功能，则使用它。
        // 目前，返回 Unsupported。
        let duration_ms = start.elapsed().as_millis() as u64;
        tracing::error!(
            code = "decode_error",
            error = "AVIF decoder not available; use HEIF reader for AVIF files",
            duration_ms = duration_ms,
            "decode failed",
        );
        Err(IoError::Decode {
            format: "avif",
            reason: "AVIF decoder not available; use HEIF reader for AVIF files".into(),
        })
    }
}

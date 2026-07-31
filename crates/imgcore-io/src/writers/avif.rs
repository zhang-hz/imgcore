use async_trait::async_trait;
use imgcore_buffer::SharedImage;
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;

use crate::{ImageWriter, IoError, IoResult};

pub struct AvifWriter;

#[async_trait]
impl ImageWriter for AvifWriter {
    fn format_name(&self) -> &'static str {
        "avif"
    }
    fn supported_extensions(&self) -> &[&'static str] {
        &["avif"]
    }
    async fn write(
        &self,
        path: &Path,
        _image: &SharedImage,
        _meta: &MetaDataBag,
        _params: &Value,
    ) -> IoResult<()> {
        let start = std::time::Instant::now();
        tracing::info!(code = "encode_start", path = %path.display(), "encode started");
        let duration_ms = start.elapsed().as_millis() as u64;
        tracing::error!(
            code = "encode_error",
            error = "AVIF encoder not available; use ravif if the avif feature is enabled",
            duration_ms = duration_ms,
            "encode failed",
        );
        Err(IoError::Encode {
            format: "avif",
            reason: "AVIF encoder not available; use ravif if the avif feature is enabled".into(),
        })
    }
}

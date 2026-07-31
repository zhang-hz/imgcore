use async_trait::async_trait;
use imgcore_buffer::SharedImage;
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;

use crate::{ImageWriter, IoError, IoResult};

pub struct HeifWriter;

#[async_trait]
impl ImageWriter for HeifWriter {
    fn format_name(&self) -> &'static str {
        "heif"
    }
    fn supported_extensions(&self) -> &[&'static str] {
        &["heic", "heif"]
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
            error = "HEIF encoder not fully implemented yet (requires libheif encoder)",
            duration_ms = duration_ms,
            "encode failed",
        );
        Err(IoError::Encode {
            format: "heif",
            reason: "HEIF encoder not fully implemented yet (requires libheif encoder)".into(),
        })
    }
}

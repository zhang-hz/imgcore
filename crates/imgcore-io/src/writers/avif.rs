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
        _path: &Path,
        _image: &SharedImage,
        _meta: &MetaDataBag,
        _params: &Value,
    ) -> IoResult<()> {
        Err(IoError::Encode {
            format: "avif",
            reason: "AVIF encoder not available; use ravif if the avif feature is enabled".into(),
        })
    }
}

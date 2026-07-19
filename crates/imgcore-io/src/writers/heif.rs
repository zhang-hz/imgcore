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
        _path: &Path,
        _image: &SharedImage,
        _meta: &MetaDataBag,
        _params: &Value,
    ) -> IoResult<()> {
        Err(IoError::Encode {
            format: "heif",
            reason: "HEIF encoder not fully implemented yet (requires libheif encoder)".into(),
        })
    }
}

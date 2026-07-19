#![allow(clippy::all)]
use crate::{ImageReader, ImageWriter, IoError, IoResult};
use imgcore_buffer::SharedImage;
use imgcore_meta::MetaDataBag;
use std::collections::HashMap;
use std::path::Path;

/// 格式解码/编码器的注册表。
///
/// 管理所有已注册 reader/writer,根据格式名自动路由。
pub struct CodecRegistry {
    readers: HashMap<&'static str, Box<dyn ImageReader>>,
    writers: HashMap<&'static str, Box<dyn ImageWriter>>,
}

impl CodecRegistry {
    pub fn new() -> Self {
        Self {
            readers: HashMap::new(),
            writers: HashMap::new(),
        }
    }

    pub fn register_reader(&mut self, reader: Box<dyn ImageReader>) {
        self.readers.insert(reader.format_name(), reader);
    }

    pub fn register_writer(&mut self, writer: Box<dyn ImageWriter>) {
        self.writers.insert(writer.format_name(), writer);
    }

    /// 读取文件(自动检测格式)。
    pub async fn read(&self, path: &Path) -> IoResult<(SharedImage, MetaDataBag)> {
        let format = super::FormatDetector::detect_file(path).await?;
        match format.as_deref().and_then(|f| self.readers.get(f)) {
            Some(reader) => reader.read(path, &serde_json::json!({})).await,
            None => Err(IoError::Unsupported {
                format: path.display().to_string(),
            }),
        }
    }

    /// 写入文件(根据扩展名选择格式)。
    pub async fn write(
        &self,
        path: &Path,
        image: &SharedImage,
        meta: &MetaDataBag,
    ) -> IoResult<()> {
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        for w in self.writers.values() {
            if w.supported_extensions().contains(&ext.as_str()) {
                return w.write(path, image, meta, &serde_json::json!({})).await;
            }
        }
        Err(IoError::Unsupported { format: ext })
    }

    /// 列出所有已注册格式。
    pub fn formats(&self) -> Vec<&'static str> {
        let mut f: Vec<_> = self.readers.keys().copied().collect();
        f.sort();
        f
    }
}

impl Default for CodecRegistry {
    fn default() -> Self {
        Self::new()
    }
}

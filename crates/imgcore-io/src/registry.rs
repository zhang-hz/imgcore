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
    ///
    /// 不带编码参数（等效 `write_with_params(path, image, meta, json!({}))`）。
    /// F21：编码参数透传请用 [`CodecRegistry::write_with_params`]——
    /// 旧实现硬编码空参数，导致 quality 等在注册表路径完全失效。
    pub async fn write(
        &self,
        path: &Path,
        image: &SharedImage,
        meta: &MetaDataBag,
    ) -> IoResult<()> {
        self.write_with_params(path, image, meta, &serde_json::json!({}))
            .await
    }

    /// 写入文件（带编码参数，透传给目标 writer）。
    ///
    /// F21 修复：quality / compression / progressive 等参数经此方法直达
    /// writer（如 `StdImageWriter` 的 JPEG quality 钳制与 PNG compression）。
    pub async fn write_with_params(
        &self,
        path: &Path,
        image: &SharedImage,
        meta: &MetaDataBag,
        params: &serde_json::Value,
    ) -> IoResult<()> {
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        for w in self.writers.values() {
            if w.supported_extensions().contains(&ext.as_str()) {
                return w.write(path, image, meta, params).await;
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

// ============================================================================
// 内置 codec 全量注册（G10）
// ============================================================================

use crate::readers::avif::AvifReader;
use crate::readers::heif::HeifReader;
use crate::readers::jxl::JpegXlReader;
use crate::readers::raw::LibRawReader;
use crate::readers::standard::StdImageReader;
use crate::writers::avif::AvifWriter;
use crate::writers::heif::HeifWriter;
use crate::writers::jxl::JpegXlWriter;
use crate::writers::standard::StdImageWriter;

/// 以 `FormatDetector` 产出的格式名为键包装 reader。
///
/// `CodecRegistry::read` 依据文件魔数检测结果（如 `"jpeg"`/`"png"`/`"dng"`，见
/// `format.rs`）路由，而 `format_name()` 即注册表键；一个多格式 reader
/// （`StdImageReader` 支持 jpeg/png/tiff/webp/bmp，`LibRawReader` 支持全部 RAW）
/// 因此需按每个检测名各注册一份。与 `imgcore-tasks/tests/e2e_batch.rs`
/// 中 `JpegReader(StdImageReader)` 的包装模式一致。
struct NamedReader<R> {
    inner: R,
    name: &'static str,
}

#[async_trait::async_trait]
impl<R: ImageReader> ImageReader for NamedReader<R> {
    fn format_name(&self) -> &'static str {
        self.name
    }

    fn can_read(&self, path: &Path) -> bool {
        self.inner.can_read(path)
    }

    async fn read(
        &self,
        path: &Path,
        params: &serde_json::Value,
    ) -> IoResult<(SharedImage, MetaDataBag)> {
        self.inner.read(path, params).await
    }
}

/// 注册全部内置 reader/writer。受 feature 门控（std/raw/jxl/avif/heif/meta 默认全开）。
///
/// reader 以 `FormatDetector` 可产出的格式名注册（魔数检测名）；writer 按扩展名
/// 分派（`supported_extensions`），其 `format_name` 仅作注册表键、不影响路由。
pub fn register_all_builtin(registry: &mut CodecRegistry) {
    #[cfg(feature = "std")]
    {
        for name in ["jpeg", "png", "webp", "tiff"] {
            registry.register_reader(Box::new(NamedReader {
                inner: StdImageReader,
                name,
            }));
        }
        registry.register_writer(Box::new(StdImageWriter));
    }
    #[cfg(feature = "raw")]
    {
        // FormatDetector 对 RAW 魔数的产出名（见 format.rs）
        for name in ["dng", "cr2", "nef", "arw", "raf"] {
            registry.register_reader(Box::new(NamedReader {
                inner: LibRawReader,
                name,
            }));
        }
    }
    #[cfg(feature = "jxl")]
    {
        registry.register_reader(Box::new(JpegXlReader));
        registry.register_writer(Box::new(JpegXlWriter));
    }
    #[cfg(feature = "avif")]
    {
        registry.register_reader(Box::new(AvifReader));
        registry.register_writer(Box::new(AvifWriter));
    }
    #[cfg(feature = "heif")]
    {
        registry.register_reader(Box::new(HeifReader));
        registry.register_writer(Box::new(HeifWriter));
    }
}

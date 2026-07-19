#![allow(clippy::all)]
use async_trait::async_trait;
use imgcore_buffer::SharedImage;
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;

use crate::IoResult;

/// 图像文件编码器的抽象 trait。
#[async_trait]
pub trait ImageWriter: Send + Sync {
    /// 格式名称。
    fn format_name(&self) -> &'static str;
    /// 支持的扩展名列表(如 ["jpg", "jpeg", "png"])。
    fn supported_extensions(&self) -> &[&'static str];
    /// 编码图像+元数据并写入文件。
    async fn write(
        &self,
        path: &Path,
        image: &SharedImage,
        meta: &MetaDataBag,
        params: &Value,
    ) -> IoResult<()>;
}

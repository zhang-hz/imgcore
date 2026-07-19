#![allow(clippy::all)]
use async_trait::async_trait;
use imgcore_buffer::SharedImage;
use imgcore_meta::MetaDataBag;
use serde_json::Value;
use std::path::Path;

use crate::IoResult;

/// 图像文件解码器的抽象 trait。
///
/// 每个格式实现此 trait 以提供统一的解码接口。解码器将原始文件数据
/// 转换为 `SharedImage`(32 位浮点 Interleaved RGBA)和 `MetaDataBag`。
#[async_trait]
pub trait ImageReader: Send + Sync {
    /// 格式名称,例如 "raw" / "jxl" / "avif" / "heif" / "standard"。
    fn format_name(&self) -> &'static str;
    /// 通过文件扩展名预判断是否能处理此文件。
    fn can_read(&self, path: &Path) -> bool;
    /// 解码文件并返回图像+元数据。
    async fn read(&self, path: &Path, params: &Value) -> IoResult<(SharedImage, MetaDataBag)>;
}

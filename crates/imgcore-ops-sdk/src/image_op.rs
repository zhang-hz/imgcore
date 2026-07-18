use imgcore_buffer::SharedImage;
use serde_json::Value;
use std::any::Any;

use crate::context::OpContext;
use crate::errors::{OpError, SchemaError};
use crate::port::PortMeta;

/// 所有算子的根 trait（input / output / 内置 / 插件统一）。
///
/// 实现必须满足 `Send + Sync`，且行为上应当是纯函数
///（相同的输入图像 + 参数应当产生相同的输出）。
pub trait ImageOp: Send + Sync {
    /// 返回算子的唯一标识符。
    fn id(&self) -> &str;
    /// 返回算子的 JSON Schema，描述参数的结构与约束。
    fn schema(&self) -> &Value;
    /// 返回算子当前设置的参数。
    fn params(&self) -> &Value;
    /// 设置算子参数，若参数不合法则返回 [`SchemaError`]。
    fn set_params(&mut self, params: Value) -> Result<(), SchemaError>;

    /// 返回输入端口元信息列表，默认返回空（无输入端口）。
    fn inputs_meta(&self) -> &[PortMeta] {
        &[]
    }
    /// 返回输出端口元信息列表，默认返回空（无输出端口）。
    fn outputs_meta(&self) -> &[PortMeta] {
        &[]
    }

    /// 执行算子的核心处理逻辑。
    ///
    /// # 参数
    /// * `ctx` — 算子执行上下文（线程池、ROI、取消令牌）。
    /// * `inputs` — 输入图像列表，按端口顺序排列。
    ///
    /// # 返回值
    /// 处理后的输出图像列表，按端口顺序排列。
    fn process(
        &self,
        ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError>;

    /// 当前算子是否需要 I/O 前置准备（例如文件读取），默认不需要。
    fn needs_io(&self) -> bool {
        false
    }

    /// 返回 `&dyn Any` 以便向下转型为具体算子类型。
    fn as_any(&self) -> &dyn Any;
}

/// 类型别名，表示堆上分配的 `Box<dyn ImageOp>`。
pub type BoxedImageOp = Box<dyn ImageOp>;

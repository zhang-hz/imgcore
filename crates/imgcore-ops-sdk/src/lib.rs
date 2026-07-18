//! imgcore-ops-sdk:算子 SDK 契约(trait + 注册表)
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

/// 算子执行上下文模块（线程池、ROI、取消令牌）。
pub mod context;
/// 错误类型模块（算子错误、Schema 校验错误）。
pub mod errors;
/// 核心算子 trait（[`ImageOp`]）定义。
pub mod image_op;
/// 输入算子 trait 和内存输入实现。
pub mod input;
/// 输出算子 trait 和内存输出实现。
pub mod output;
/// 端口元信息模块。
pub mod port;
/// 算子注册表模块。
pub mod registry;

pub use context::{CancelToken, OpContext, ProgressFn, Rect};
pub use errors::{OpError, SchemaError};
pub use image_op::{BoxedImageOp, ImageOp};
pub use input::{InputOp, MemoryInput};
pub use output::{MemoryOutput, OutputOp};
pub use port::PortMeta;
pub use registry::{OpCategory, OpDescriptor, OpRegistry};

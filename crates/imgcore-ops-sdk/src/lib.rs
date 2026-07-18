//! imgcore-ops-sdk:算子 SDK 契约(trait + 注册表)
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

pub mod context;
pub mod errors;
pub mod image_op;
pub mod input;
pub mod output;
pub mod port;
pub mod registry;

pub use context::{CancelToken, OpContext, ProgressFn, Rect};
pub use errors::{OpError, SchemaError};
pub use image_op::{BoxedImageOp, ImageOp};
pub use input::{InputOp, MemoryInput};
pub use output::{MemoryOutput, OutputOp};
pub use port::PortMeta;
pub use registry::{OpCategory, OpDescriptor, OpRegistry};

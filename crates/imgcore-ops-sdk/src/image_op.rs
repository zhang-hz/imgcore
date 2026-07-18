use imgcore_buffer::SharedImage;
use serde_json::Value;

use crate::context::OpContext;
use crate::errors::{OpError, SchemaError};
use crate::port::PortMeta;

/// 所有算子的根 trait(input/output/内置/插件统一)。
/// 实现必须是 Send + Sync 且纯函数(同 input + params → 同 output)。
pub trait ImageOp: Send + Sync {
    fn id(&self) -> &str;
    fn schema(&self) -> &Value;
    fn params(&self) -> &Value;
    fn set_params(&mut self, params: Value) -> Result<(), SchemaError>;

    fn inputs_meta(&self) -> &[PortMeta] { &[] }
    fn outputs_meta(&self) -> &[PortMeta] { &[] }

    fn process(
        &self,
        ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError>;

    fn needs_io(&self) -> bool { false }
}

pub type BoxedImageOp = Box<dyn ImageOp>;

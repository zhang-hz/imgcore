//! imgcore-schema: JSON Schema validation + custom widget types + builtin operator schemas
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

/// Schema 错误类型。
pub mod types;
/// JSON Schema 校验工具。
pub mod validate;
/// 从 Rust 类型生成 JSON Schema。
pub mod generate;
/// 自定义 UI 小部件类型与特质。
pub mod widgets;
/// 10 个内置算子的 JSON Schema 定义。
pub mod builtin_schemas;

pub use types::SchemaError;
pub use validate::validate;
pub use generate::generate;
pub use widgets::{CustomWidget, WidgetKind, WidgetContext, WidgetHandle, WidgetError};
pub use builtin_schemas::{
    input_schema,
    output_schema,
    exposure_schema,
    tone_curve_schema,
    levels_schema,
    white_balance_schema,
    contrast_sat_vibrance_schema,
    crop_rotate_flip_schema,
    metadata_schema,
    color_space_schema,
};

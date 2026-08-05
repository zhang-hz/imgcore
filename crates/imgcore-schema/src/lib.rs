//! imgcore-schema: JSON Schema validation + custom widget types + builtin operator schemas
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

/// 10 个内置算子的 JSON Schema 定义。
pub mod builtin_schemas;
/// 从 Rust 类型生成 JSON Schema。
pub mod generate;
/// Schema 错误类型。
pub mod types;
/// JSON Schema 校验工具。
pub mod validate;
/// 自定义 UI 小部件类型与特质。
pub mod widgets;

pub use builtin_schemas::{
    color_space_schema, contrast_sat_vibrance_schema, crop_rotate_flip_schema, exposure_schema,
    input_schema, levels_schema, metadata_schema, output_schema, tone_curve_schema,
    white_balance_schema,
};
pub use generate::generate;
pub use types::SchemaError;
pub use validate::{fill_defaults, validate};
pub use widgets::{CustomWidget, WidgetContext, WidgetError, WidgetHandle, WidgetKind};

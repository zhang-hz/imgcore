//! imgcore-schema: JSON Schema validation + custom widget types + builtin operator schemas
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

pub mod types;
pub mod validate;
pub mod generate;
pub mod widgets;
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

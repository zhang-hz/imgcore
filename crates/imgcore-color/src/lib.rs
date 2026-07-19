#![warn(missing_docs)]
//! imgcore-color:色彩管理(ICC v4.4 + 3D LUT)。

pub mod errors;
pub mod transform;

pub use errors::{ColorError, ColorResult};
pub use transform::{ColorIntent, IccTransform};

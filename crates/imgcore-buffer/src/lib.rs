//! imgcore-buffer:图像数据结构
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

pub mod aligned;
pub mod color_space;
pub mod errors;
pub mod icc;
pub mod image;
pub mod orientation;
pub mod rect;

pub use aligned::AlignedVec;
pub use color_space::ColorSpaceTag;
pub use errors::{ImageError, ImageResult};
pub use icc::IccProfile;
pub use image::{cow_clone_for_write, ImageF32, SharedImage};
pub use orientation::{Orientation, PremultipliedAlpha};
pub use rect::Rect;

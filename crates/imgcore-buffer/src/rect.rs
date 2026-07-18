use serde::{Deserialize, Serialize};

/// A 2D rectangle represented by its top-left corner and dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    /// 矩形左上角 X 坐标(以像素为单位)。
    pub x: u32,
    /// 矩形左上角 Y 坐标(以像素为单位)。
    pub y: u32,
    /// 矩形宽度(以像素为单位)。
    pub width: u32,
    /// 矩形高度(以像素为单位)。
    pub height: u32,
}

impl Rect {
    /// Create a new rect with the given origin and dimensions.
    pub fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Create an empty rect (zero width and height).
    pub fn empty() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        }
    }

    /// Return true if either dimension is zero.
    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// Compute the area of the rect (width * height).
    pub fn area(&self) -> u64 {
        self.width as u64 * self.height as u64
    }
}

use imgcore_buffer::{ColorSpaceTag, ImageF32};
use std::sync::Arc;

/// Build a horizontal-vertical gradient test image (RGBA, f32).
///
/// The red channel varies horizontally, green varies vertically, blue is the
/// inverse of green, and alpha is 1.0.
pub fn gradient(w: u32, h: u32) -> Arc<ImageF32> {
    let mut img =
        ImageF32::new(w, h, 4, ColorSpaceTag::LinearRgb).expect("valid test fixture dimensions");
    for y in 0..h {
        for x in 0..w {
            let fx = x as f32 / w.max(1) as f32;
            let fy = y as f32 / h.max(1) as f32;
            img.pixel_mut(x, y)
                .copy_from_slice(&[fx, fy, 1.0 - fy, 1.0]);
        }
    }
    Arc::new(img)
}

/// Build a SMPTE-style color bars test image (7 vertical bars, RGBA, f32).
///
/// The bars are, from left to right: white, yellow, cyan, green, magenta,
/// red, and blue. Alpha is 1.0 everywhere.
pub fn color_bars(w: u32, h: u32) -> Arc<ImageF32> {
    let mut img =
        ImageF32::new(w, h, 4, ColorSpaceTag::LinearRgb).expect("valid test fixture dimensions");
    let colors: [(f32, f32, f32); 7] = [
        (1.0, 1.0, 1.0), // white
        (1.0, 1.0, 0.0), // yellow
        (0.0, 1.0, 1.0), // cyan
        (0.0, 1.0, 0.0), // green
        (1.0, 0.0, 1.0), // magenta
        (1.0, 0.0, 0.0), // red
        (0.0, 0.0, 1.0), // blue
    ];
    let bar_w = w / 7;
    for y in 0..h {
        for (i, &(r, g, b)) in colors.iter().enumerate() {
            for x in (i as u32 * bar_w)..((i + 1) as u32 * bar_w).min(w) {
                img.pixel_mut(x, y).copy_from_slice(&[r, g, b, 1.0]);
            }
        }
    }
    Arc::new(img)
}

/// Create a solid-color RGBA f32 test image.
///
/// Every pixel is filled with the given `(r, g, b, a)` values.
pub fn solid(r: f32, g: f32, b: f32, a: f32, w: u32, h: u32) -> Arc<ImageF32> {
    let mut img =
        ImageF32::new(w, h, 4, ColorSpaceTag::LinearRgb).expect("valid test fixture dimensions");
    for y in 0..h {
        for x in 0..w {
            img.pixel_mut(x, y).copy_from_slice(&[r, g, b, a]);
        }
    }
    Arc::new(img)
}

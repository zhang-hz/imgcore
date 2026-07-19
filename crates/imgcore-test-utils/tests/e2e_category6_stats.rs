//! E2E tests for Category 6: Image statistics / analysis.
//!
//! Verifies histogram bin counts, waveform dimensions, pixel sampling,
//! region statistics with/without ROI and clamped bounds. Implemented per
//! spec §8.10.

use imgcore_buffer::{ColorSpaceTag, ImageF32, ImageInspector, Rect};

#[test]
fn e2e_c6_histogram_all_zeros() {
    // 8x8 RGBA zero image → 64 zero-valued red samples → all in bin 0.
    let img = ImageF32::new(8, 8, 4, ColorSpaceTag::LinearRgb).unwrap();
    let h = ImageInspector::histogram(&img, 64);
    assert_eq!(h.bins, 64);
    assert_eq!(
        h.red[0], 64,
        "all-zero image should have all red samples in bin 0"
    );
    assert_eq!(h.red[63], 0, "no samples in the top bin");
}

#[test]
fn e2e_c6_histogram_all_ones() {
    // 8x8 RGBA image filled with 1.0 → all red samples in the last bin.
    let mut img = ImageF32::new(8, 8, 4, ColorSpaceTag::LinearRgb).unwrap();
    for y in 0..8u32 {
        for x in 0..8u32 {
            img.pixel_mut(x, y).copy_from_slice(&[1.0, 1.0, 1.0, 1.0]);
        }
    }
    let h = ImageInspector::histogram(&img, 64);
    assert_eq!(h.bins, 64);
    assert_eq!(h.red[63], 64);
}

#[test]
fn e2e_c6_pixel_sample_zero_zero() {
    let img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
    let s = ImageInspector::sample(&img, 0, 0);
    assert_eq!(s.x, 0);
    assert_eq!(s.y, 0);
    // All four channels of a freshly created image read as 0.0.
    assert_eq!(s.rgba, [0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn e2e_c6_pixel_sample_max_coords() {
    let mut img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
    img.pixel_mut(3, 3).copy_from_slice(&[0.25, 0.5, 0.75, 1.0]);
    let s = ImageInspector::sample(&img, 3, 3);
    assert_eq!(s.x, 3);
    assert_eq!(s.y, 3);
    assert!((s.rgba[0] - 0.25).abs() < 1e-5);
    assert!((s.rgba[1] - 0.5).abs() < 1e-5);
    assert!((s.rgba[2] - 0.75).abs() < 1e-5);
}

#[test]
fn e2e_c6_region_stats_no_roi() {
    let img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
    let stats = ImageInspector::region_stats(&img, None);
    // 4 channels * 4 * 4 = 64 sample-counted entries.
    assert_eq!(stats.count, 4 * 4 * 4);
    // All-zero image: mean for every channel is zero.
    assert_eq!(stats.mean, [0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn e2e_c6_region_stats_roi_partial() {
    let mut img = ImageF32::new(8, 8, 4, ColorSpaceTag::LinearRgb).unwrap();
    // Fill top-left 4x4 with 0.5 RGB, alpha 1.0; leave the rest at zero.
    for y in 0..4u32 {
        for x in 0..4u32 {
            img.pixel_mut(x, y).copy_from_slice(&[0.5, 0.5, 0.5, 1.0]);
        }
    }
    let roi = Rect {
        x: 0,
        y: 0,
        width: 4,
        height: 4,
    };
    let stats = ImageInspector::region_stats(&img, Some(roi));
    assert_eq!(stats.count, 4 * 4 * 4);
    assert!((stats.mean[0] - 0.5).abs() < 1e-5);
    assert!((stats.mean[1] - 0.5).abs() < 1e-5);
    assert!((stats.mean[2] - 0.5).abs() < 1e-5);
}

#[test]
fn e2e_c6_waveform_dimensions() {
    let img = ImageF32::new(8, 16, 4, ColorSpaceTag::LinearRgb).unwrap();
    let w = ImageInspector::waveform(&img, 128);
    assert_eq!(w.bins, 128);
    assert_eq!(w.red.len(), 16, "one row per image row");
    assert_eq!(w.red[0].len(), 128);
}

#[test]
fn e2e_c6_histogram_empty_image() {
    // 1x1 zero image → exactly one zero sample → exactly one entry in bin 0.
    let img = ImageF32::new(1, 1, 4, ColorSpaceTag::LinearRgb).unwrap();
    let h = ImageInspector::histogram(&img, 32);
    assert_eq!(h.bins, 32);
    assert_eq!(h.red[0], 1);
}

#[test]
fn e2e_c6_histogram_1channel_image() {
    let img = ImageF32::new(4, 4, 1, ColorSpaceTag::LinearRgb).unwrap();
    let h = ImageInspector::histogram(&img, 16);
    assert_eq!(h.bins, 16);
    // 16 zero-valued mono pixels → red count is 16.
    assert_eq!(h.red[0], 16);
}

#[test]
fn e2e_c6_region_stats_extreme_roi() {
    let img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
    // ROI extends well past the image; the implementation must clamp
    // gracefully so we end up counting the entire image.
    let roi = Rect {
        x: 0,
        y: 0,
        width: 100,
        height: 100,
    };
    let stats = ImageInspector::region_stats(&img, Some(roi));
    assert_eq!(
        stats.count,
        4 * 4 * 4,
        "clamped ROI should cover whole image"
    );
}

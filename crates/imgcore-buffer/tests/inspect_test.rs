use imgcore_buffer::{ColorSpaceTag, ImageF32, ImageInspector, Rect};

#[test]
fn test_histogram_basic() {
    let mut img = ImageF32::new(4, 4, 4, ColorSpaceTag::Srgb).unwrap();
    // Fill with red (1.0, 0.0, 0.0, 1.0)
    for y in 0..4 {
        for x in 0..4 {
            img.pixel_mut(x, y).copy_from_slice(&[1.0, 0.0, 0.0, 1.0]);
        }
    }
    let h = ImageInspector::histogram(&img, 256);
    assert_eq!(h.bins, 256);
    assert_eq!(h.red.len(), 256);
    assert_eq!(h.green.len(), 256);
    assert_eq!(h.blue.len(), 256);
    assert_eq!(h.luma.len(), 256);
    assert_eq!(h.red[255], 16); // All 16 pixels are red (bin 255)
    assert_eq!(h.green[0], 16); // All green channel are 0 (bin 0)
    assert_eq!(h.blue[0], 16);
    // luma = 0.299 * 1.0 + 0.587 * 0.0 + 0.114 * 0.0 = 0.299 -> bin ~76
    let luma_total: u32 = h.luma.iter().sum();
    assert_eq!(luma_total, 16);
}

#[test]
fn test_histogram_empty_bins() {
    let img = ImageF32::new(2, 2, 4, ColorSpaceTag::Srgb).unwrap();
    let h = ImageInspector::histogram(&img, 0);
    assert_eq!(h.bins, 0);
    assert!(h.red.is_empty());
    assert!(h.luma.is_empty());
}

#[test]
fn test_histogram_clamps_out_of_range() {
    let mut img = ImageF32::new(2, 2, 4, ColorSpaceTag::LinearRgb).unwrap();
    img.pixel_mut(0, 0).copy_from_slice(&[2.0, -0.5, 1.0, 1.0]);
    img.pixel_mut(1, 0).copy_from_slice(&[1.0, 1.0, 0.0, 1.0]);
    img.pixel_mut(0, 1).copy_from_slice(&[0.0, 0.0, 1.0, 1.0]);
    img.pixel_mut(1, 1).copy_from_slice(&[0.0, 0.0, 0.0, 1.0]);
    let h = ImageInspector::histogram(&img, 4);
    assert_eq!(h.bins, 4);
    // 2.0 clamps to bin 3, -0.5 clamps to bin 0, 1.0 -> bin 3
    assert_eq!(h.red[3], 2);
    assert_eq!(h.red[0], 2);
}

#[test]
fn test_pixel_sample() {
    let mut img = ImageF32::new(2, 2, 4, ColorSpaceTag::Srgb).unwrap();
    img.pixel_mut(1, 1).copy_from_slice(&[0.5, 0.6, 0.7, 0.8]);
    let s = ImageInspector::sample(&img, 1, 1);
    assert_eq!(s.x, 1);
    assert_eq!(s.y, 1);
    assert_eq!(s.rgba, [0.5, 0.6, 0.7, 0.8]);
}

#[test]
fn test_pixel_sample_three_channel() {
    let mut img = ImageF32::new(2, 2, 3, ColorSpaceTag::Srgb).unwrap();
    img.pixel_mut(0, 0).copy_from_slice(&[0.2, 0.4, 0.6]);
    let s = ImageInspector::sample(&img, 0, 0);
    assert_eq!(s.rgba, [0.2, 0.4, 0.6, 1.0]); // alpha 默认 1.0
}

#[test]
fn test_pixel_sample_one_channel() {
    let mut img = ImageF32::new(2, 2, 1, ColorSpaceTag::Srgb).unwrap();
    img.pixel_mut(0, 0).copy_from_slice(&[0.7]);
    let s = ImageInspector::sample(&img, 0, 0);
    assert_eq!(s.rgba, [0.7, 0.0, 0.0, 1.0]);
}

#[test]
fn test_region_stats_uniform() {
    let img = ImageF32::new(8, 8, 4, ColorSpaceTag::LinearRgb).unwrap(); // All zeros
    let stats = ImageInspector::region_stats(&img, None);
    assert_eq!(stats.count, 8 * 8 * 4);
    assert_eq!(stats.mean, [0.0, 0.0, 0.0, 0.0]);
    assert_eq!(stats.min, [0.0, 0.0, 0.0, 0.0]);
    assert_eq!(stats.max, [0.0, 0.0, 0.0, 0.0]);
    assert_eq!(stats.std_dev, [0.0, 0.0, 0.0, 0.0]);
    assert!(stats.roi.is_none());
}

#[test]
fn test_region_stats_with_roi() {
    let mut img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
    for y in 0..4 {
        for x in 0..4 {
            img.pixel_mut(x, y).copy_from_slice(&[0.5, 0.5, 0.5, 1.0]);
        }
    }
    let roi = Rect {
        x: 0,
        y: 0,
        width: 2,
        height: 2,
    };
    let stats = ImageInspector::region_stats(&img, Some(roi));
    assert_eq!(stats.count, 2 * 2 * 4);
    assert_eq!(stats.mean, [0.5, 0.5, 0.5, 1.0]);
    assert_eq!(stats.min, [0.5, 0.5, 0.5, 1.0]);
    assert_eq!(stats.max, [0.5, 0.5, 0.5, 1.0]);
    assert!(stats.roi.is_some());
}

#[test]
fn test_region_stats_roi_clamped_to_image() {
    let mut img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
    img.pixel_mut(0, 0).copy_from_slice(&[1.0, 1.0, 1.0, 1.0]);
    // ROI 超出图像范围应被 clamp
    let roi = Rect {
        x: 2,
        y: 2,
        width: 100,
        height: 100,
    };
    let stats = ImageInspector::region_stats(&img, Some(roi));
    // 实际扫描 2x2=4 像素,共 16 样本
    assert_eq!(stats.count, 2 * 2 * 4);
}

#[test]
fn test_region_stats_all_nan_returns_zero_stats() {
    let mut img = ImageF32::new(2, 2, 4, ColorSpaceTag::LinearRgb).unwrap();
    for y in 0..2 {
        for x in 0..2 {
            img.pixel_mut(x, y)
                .copy_from_slice(&[f32::NAN, f32::NAN, f32::NAN, f32::NAN]);
        }
    }
    let stats = ImageInspector::region_stats(&img, None);
    assert_eq!(stats.count, 0);
    assert_eq!(stats.mean, [0.0; 4]);
    assert_eq!(stats.std_dev, [0.0; 4]);
    assert_eq!(stats.min, [0.0; 4]);
    assert_eq!(stats.max, [0.0; 4]);
}

#[test]
fn test_waveform_basic() {
    let img = ImageF32::new(2, 4, 4, ColorSpaceTag::Srgb).unwrap();
    let w = ImageInspector::waveform(&img, 64);
    assert_eq!(w.bins, 64);
    assert_eq!(w.red.len(), 4); // 4 rows
    assert_eq!(w.green.len(), 4);
    assert_eq!(w.blue.len(), 4);
    for row in &w.red {
        assert_eq!(row.len(), 64);
    }
}

#[test]
fn test_waveform_total_matches_histogram() {
    let mut img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
    for y in 0..4 {
        for x in 0..4 {
            img.pixel_mut(x, y).copy_from_slice(&[0.3, 0.4, 0.5, 1.0]);
        }
    }
    let h = ImageInspector::histogram(&img, 16);
    let w = ImageInspector::waveform(&img, 16);
    // 直方图总和 = 波形图按行求和
    let hist_total: u64 = h.red.iter().map(|&v| v as u64).sum();
    let wave_total: u64 = w.red.iter().flatten().map(|&v| v as u64).sum();
    assert_eq!(hist_total, wave_total);
    assert_eq!(hist_total, 4 * 4);
}

#[test]
fn test_handles_nan() {
    let mut img = ImageF32::new(2, 2, 4, ColorSpaceTag::LinearRgb).unwrap();
    img.pixel_mut(0, 0)
        .copy_from_slice(&[f32::NAN, 0.0, 0.0, 1.0]);
    let stats = ImageInspector::region_stats(&img, None);
    // NaN should be skipped, not panicking
    assert!(stats.count < (4 * 4 * 4)); // some pixels excluded due to NaN
    assert_eq!(stats.count, 15); // 16 total samples - 1 NaN = 15
}

#[test]
fn test_handles_nan_in_histogram() {
    let mut img = ImageF32::new(2, 2, 4, ColorSpaceTag::LinearRgb).unwrap();
    img.pixel_mut(0, 0)
        .copy_from_slice(&[f32::NAN, 0.0, 0.0, 1.0]);
    let h = ImageInspector::histogram(&img, 8);
    // 总样本数仍应为 16,NaN 计入 bin 0
    let total: u64 = h.red.iter().map(|&v| v as u64).sum();
    assert_eq!(total, 4);
    // NaN 落到 bin 0
    assert!(h.red[0] >= 1);
}

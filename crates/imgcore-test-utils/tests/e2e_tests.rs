use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_test_utils::{color_bars, gradient};
use std::sync::Arc;

#[test]
fn e2e_gradient_has_expected_pixels() {
    let img = gradient(4, 4);
    let p = img.pixel(0, 0);
    assert!((p[0] - 0.0).abs() < 1e-5, "gradient(0,0).r should be 0");
}

#[test]
fn e2e_color_bars_seven_segments() {
    let img = color_bars(14, 2);
    let p = img.pixel(1, 0);
    assert!((p[0] - 1.0).abs() < 1e-5, "bar 0 should be white");
    let p = img.pixel(12, 0);
    assert!((p[2] - 1.0).abs() < 1e-5, "last bar should be blue");
}

#[test]
fn e2e_solid_color_uniform() {
    let img = imgcore_test_utils::solid(0.5, 0.25, 0.75, 1.0, 32, 32);
    let p = img.pixel(15, 15);
    assert!((p[0] - 0.5).abs() < 1e-5);
    assert!((p[1] - 0.25).abs() < 1e-5);
    assert!((p[2] - 0.75).abs() < 1e-5);
    assert!((p[3] - 1.0).abs() < 1e-5);
}

#[test]
fn e2e_image_dim_validation() {
    assert!(ImageF32::new(0, 10, 4, ColorSpaceTag::Srgb).is_err());
    assert!(ImageF32::new(10, 0, 4, ColorSpaceTag::Srgb).is_err());
    assert!(ImageF32::new(10, 10, 0, ColorSpaceTag::Srgb).is_err());
    assert!(ImageF32::new(10, 10, 5, ColorSpaceTag::Srgb).is_err());
    assert!(ImageF32::new(10, 10, 1, ColorSpaceTag::Srgb).is_ok());
    assert!(ImageF32::new(10, 10, 3, ColorSpaceTag::Srgb).is_ok());
    assert!(ImageF32::new(10, 10, 4, ColorSpaceTag::Srgb).is_ok());
}

#[test]
fn e2e_stride_alignment() {
    let img = ImageF32::new(1921, 1, 4, ColorSpaceTag::LinearRgb).unwrap();
    assert_eq!(img.stride_bytes() as usize % 64, 0);
}

#[test]
fn e2e_arc_shared_image_multiple_readers() {
    let img = gradient(8, 8);
    let s1 = Arc::clone(&img);
    let s2 = Arc::clone(&img);
    assert_eq!(s1.as_slice(), s2.as_slice());
}

#[test]
fn e2e_cow_clone_preserves_data() {
    use imgcore_buffer::cow_clone_for_write;
    let img = imgcore_test_utils::solid(0.3, 0.6, 0.9, 1.0, 4, 4);
    let cloned = cow_clone_for_write(&img).unwrap();
    let p1 = img.pixel(0, 0);
    let p2 = cloned.pixel(0, 0);
    assert_eq!(p1, p2);
}

#[test]
fn e2e_color_space_roundtrip() {
    for cs in &[
        ColorSpaceTag::Srgb,
        ColorSpaceTag::LinearRgb,
        ColorSpaceTag::DisplayP3,
    ] {
        let img = ImageF32::new(1, 1, 4, *cs).unwrap();
        assert_eq!(img.color_space(), *cs);
    }
}

#[test]
fn e2e_edit_record_chronology() {
    use imgcore_meta::EditRecord;
    let e1 = EditRecord::new(
        "test",
        serde_json::json!({"a": 1}),
        serde_json::json!({"a": 2}),
    );
    let e2 = EditRecord::new(
        "test2",
        serde_json::json!({"b": 1}),
        serde_json::json!({"b": 2}),
    );
    assert!(
        e2.timestamp >= e1.timestamp,
        "timestamps should be monotonic"
    );
}

//! Visual diff baseline snapshots for the 8 transform/filter/color/geometry
//! built-in operators. (The remaining two built-in ops -- `image.input` and
//! `image.output` -- are I/O-only and are excluded from snapshot testing.)
//!
//! Each test:
//! 1. Generates a deterministic gradient fixture.
//! 2. Runs the operator with fixed non-identity parameters.
//! 3. Hashes the output pixel buffer (quantized to 4 decimal places to absorb
//!    float-precision noise) and snapshots the hash string.
//!
//! Hash-based snapshots give us a stable, tiny baseline that catches
//! regressions in pixel values while staying diff-friendly in code review.
//! Per spec §8.4, baseline should detect pixel-level regressions.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_ops_builtin::ops::{
    color_space::ColorSpace, contrast::Contrast, crop_rotate_flip::CropRotateFlip,
    exposure::Exposure, levels::Levels, metadata::MetadataNode, tone_curve::ToneCurve,
    white_balance::WhiteBalance,
};
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use imgcore_test_utils::gradient;

/// Compute a deterministic hash of an `ImageF32`'s pixel buffer.
///
/// The hash includes the image's dimensions and channel count so any shape
/// regression is caught as well. Each pixel value is quantized to 4 decimal
/// places to absorb float-precision noise without changing visual output.
fn fingerprint(img: &ImageF32) -> String {
    let mut hasher = DefaultHasher::new();
    img.width().hash(&mut hasher);
    img.height().hash(&mut hasher);
    img.channels().hash(&mut hasher);
    img.color_space().hash(&mut hasher);
    for &p in img.as_slice() {
        // Quantize to 4 decimal places (1e-4 per spec §8.4 tolerance).
        let q = (p * 10_000.0_f32).round() as i64;
        q.hash(&mut hasher);
    }
    format!("{:016x}", hasher.finish())
}

/// Build a fresh `OpContext` for each test. The default context is fine for
/// single-threaded processing.
fn ctx() -> OpContext {
    OpContext::new().expect("OpContext::new")
}

// ---------------------------------------------------------------------------
// Exposure
// ---------------------------------------------------------------------------

#[test]
fn snapshot_exposure() {
    let img = gradient(64, 64);
    let mut op = Exposure::new("image.exposure");
    op.set_params(serde_json::json!({"ev": 0.5})).unwrap();
    let outputs = op.process(&mut ctx(), &[img]).unwrap();
    insta::assert_yaml_snapshot!(fingerprint(&outputs[0]));
}

// ---------------------------------------------------------------------------
// Levels
// ---------------------------------------------------------------------------

#[test]
fn snapshot_levels() {
    let img = gradient(64, 64);
    let mut op = Levels::new("image.levels");
    op.set_params(serde_json::json!({
        "black_point": 0.2,
        "white_point": 0.8,
        "gamma": 1.5,
    }))
    .unwrap();
    let outputs = op.process(&mut ctx(), &[img]).unwrap();
    insta::assert_yaml_snapshot!(fingerprint(&outputs[0]));
}

// ---------------------------------------------------------------------------
// Contrast
// ---------------------------------------------------------------------------

#[test]
fn snapshot_contrast() {
    let img = gradient(64, 64);
    let mut op = Contrast::new("image.contrast");
    op.set_params(serde_json::json!({
        "contrast": 0.3,
        "saturation": 0.1,
        "vibrance": 0.2,
    }))
    .unwrap();
    let outputs = op.process(&mut ctx(), &[img]).unwrap();
    insta::assert_yaml_snapshot!(fingerprint(&outputs[0]));
}

// ---------------------------------------------------------------------------
// ToneCurve
// ---------------------------------------------------------------------------

#[test]
fn snapshot_tone_curve() {
    let img = gradient(64, 64);
    let mut op = ToneCurve::new("image.tone_curve");
    op.set_params(serde_json::json!({
        "curve_r": [0.0, 0.3, 0.7, 1.0],
        "curve_g": [0.0, 0.3, 0.7, 1.0],
        "curve_b": [0.0, 0.3, 0.7, 1.0],
    }))
    .unwrap();
    let outputs = op.process(&mut ctx(), &[img]).unwrap();
    insta::assert_yaml_snapshot!(fingerprint(&outputs[0]));
}

// ---------------------------------------------------------------------------
// WhiteBalance
// ---------------------------------------------------------------------------

#[test]
fn snapshot_white_balance() {
    let img = gradient(64, 64);
    let mut op = WhiteBalance::new("image.white_balance");
    op.set_params(serde_json::json!({"temperature": 5500.0, "tint": -10.0}))
        .unwrap();
    let outputs = op.process(&mut ctx(), &[img]).unwrap();
    insta::assert_yaml_snapshot!(fingerprint(&outputs[0]));
}

// ---------------------------------------------------------------------------
// CropRotateFlip
// ---------------------------------------------------------------------------

#[test]
fn snapshot_crop_rotate_flip() {
    let img = gradient(64, 64);
    let mut op = CropRotateFlip::new("image.crop_rotate_flip");
    op.set_params(serde_json::json!({
        "x": 10,
        "y": 10,
        "width": 40,
        "height": 40,
        "angle": 0.0,
        "flip_h": false,
        "flip_v": false,
    }))
    .unwrap();
    let outputs = op.process(&mut ctx(), &[img]).unwrap();
    insta::assert_yaml_snapshot!(fingerprint(&outputs[0]));
}

// ---------------------------------------------------------------------------
// MetadataNode (audit F33: 明确拒绝，不再 pass-through)
// ---------------------------------------------------------------------------

#[test]
fn snapshot_metadata() {
    let img = gradient(64, 64);
    let mut op = MetadataNode::new("image.metadata");
    op.set_params(serde_json::json!({"tag": "test", "value": "demo"}))
        .unwrap();
    // tag/value 非空 → 明确拒绝（元数据写入需 codec writer 路径，算子层不可达）
    let err = op.process(&mut ctx(), &[img]).unwrap_err();
    assert!(
        matches!(err, OpError::InvalidParam(_)),
        "metadata editing must be explicitly rejected: {err}"
    );
}

// ---------------------------------------------------------------------------
// ColorSpace (SP1: pass-through)
// ---------------------------------------------------------------------------

#[test]
fn snapshot_color_space() {
    let img = gradient(64, 64);
    let mut op = ColorSpace::new("image.color_space");
    op.set_params(serde_json::json!({
        "from": "srgb",
        "to": "srgb",
        "intent": "relative",
    }))
    .unwrap();
    let outputs = op.process(&mut ctx(), &[img]).unwrap();
    insta::assert_yaml_snapshot!(fingerprint(&outputs[0]));
}

// ---------------------------------------------------------------------------
// Color-space-tag regression check
// ---------------------------------------------------------------------------
//
// The fingerprint above includes `color_space()` so any regression that
// silently changes the color-space tag will fail the snapshot, even when the
// pixel values happen to match. This is a sanity check that the hash really
// covers the full image header.

#[test]
fn fingerprint_includes_color_space_tag() {
    let mut a = ImageF32::new(2, 2, 4, ColorSpaceTag::LinearRgb).unwrap();
    let mut b = ImageF32::new(2, 2, 4, ColorSpaceTag::Srgb).unwrap();
    for img in [&mut a, &mut b] {
        for y in 0..2 {
            for x in 0..2 {
                img.pixel_mut(x, y).copy_from_slice(&[0.5, 0.5, 0.5, 1.0]);
            }
        }
    }
    assert_ne!(
        fingerprint(&a),
        fingerprint(&b),
        "two identical images in different color spaces must hash differently"
    );
}

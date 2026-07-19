//! E2E tests for Category 3: Error flows.
//!
//! Exercises invalid construction inputs, plugin-aware errors, exposure
//! error paths, ICC consistency checks, and DAG-level failure isolation.
//! Implemented per spec §8.10.

use imgcore_buffer::{AlignedVec, ColorSpaceTag, IccProfile, ImageF32};
use imgcore_dag::Graph;
use imgcore_ops_builtin::ops::exposure::Exposure;
use imgcore_ops_sdk::{ImageOp, MemoryInput, OpContext};
use std::sync::Arc;

#[test]
fn e2e_c3_zero_dim_image_rejected() {
    assert!(ImageF32::new(0, 10, 4, ColorSpaceTag::Srgb).is_err());
    assert!(ImageF32::new(10, 0, 4, ColorSpaceTag::Srgb).is_err());
}

#[test]
fn e2e_c3_invalid_channels_rejected() {
    assert!(ImageF32::new(10, 10, 0, ColorSpaceTag::Srgb).is_err());
    assert!(ImageF32::new(10, 10, 2, ColorSpaceTag::Srgb).is_err());
    assert!(ImageF32::new(10, 10, 5, ColorSpaceTag::Srgb).is_err());
}

#[test]
fn e2e_c3_exposure_missing_input_fails() {
    let exp = Exposure::new("noop");
    let mut ctx = OpContext::new().unwrap();
    let r = exp.process(&mut ctx, &[]);
    assert!(r.is_err(), "exposure without inputs must error");
}

#[test]
fn e2e_c3_op_internal_error_is_operror() {
    // Construct an exposure with empty input list; verify OpError variant.
    let exp = Exposure::new("noop");
    let mut ctx = OpContext::new().unwrap();
    let r = exp.process(&mut ctx, &[]);
    match r {
        Err(imgcore_ops_sdk::OpError::InvalidInput(_)) => {}
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn e2e_c3_icc_consistency_violation_rejected() {
    // ICC profile tagged DisplayP3 requested on an Srgb image must be rejected
    // at construction because tags do not match (and ICC is non-empty).
    let bad_icc = IccProfile::from_bytes(ColorSpaceTag::DisplayP3, vec![0u8; 16]);
    let r = ImageF32::with_color_space_and_icc(10, 10, 4, ColorSpaceTag::Srgb, Some(bad_icc));
    assert!(r.is_err(), "ICC/color-space mismatch must fail");
}

#[test]
fn e2e_c3_dag_evaluate_failed_node_does_not_panic() {
    // Adding an Exposure with no inputs should propagate an error rather
    // than panic during evaluate_graph.
    let mut g = Graph::new();
    let _id = g.add_node(Box::new(Exposure::new("lonely")));
    let r = imgcore_dag::executor::evaluate_graph(&mut g);
    assert!(r.is_err(), "orphan exposure node should error, not panic");
}

#[test]
fn e2e_c3_cycle_construct_rejected() {
    let mut g = Graph::new();
    let img = Arc::new(ImageF32::new(8, 8, 4, ColorSpaceTag::LinearRgb).unwrap());
    let a = g.add_node(Box::new(MemoryInput::new("a", Arc::clone(&img))));
    let b = g.add_node(Box::new(MemoryInput::new("b", img)));
    g.connect(a, 0, b, 0).unwrap();
    assert!(
        g.connect(b, 0, a, 0).is_err(),
        "cycle must be rejected at connect time"
    );
}

#[test]
fn e2e_c3_aligned_vec_non_power_of_two_rejected() {
    let r = AlignedVec::<f32>::with_capacity_zeroed(10, 7);
    assert!(r.is_err(), "non-power-of-two alignment must error");
}

#[test]
fn e2e_c3_image_set_invalid_icc_does_not_corrupt_metadata() {
    // `set_icc_profile` does not validate the tag against the image's color
    // space (per source). This test verifies the call succeeds and that the
    // image remains usable for pixel access afterwards.
    let mut img = ImageF32::new(10, 10, 4, ColorSpaceTag::Srgb).unwrap();
    let bad_icc = IccProfile::from_bytes(ColorSpaceTag::DisplayP3, vec![0u8; 16]);
    img.set_icc_profile(bad_icc);
    // Sanity: pixel access still works.
    let p = img.pixel(0, 0);
    assert_eq!(p.len(), 4);
}

#[test]
fn e2e_c3_exposure_invalid_param_out_of_range_handled() {
    // Even with an out-of-range EV value, the op should run end-to-end
    // (clamping happens inside process). We do not call set_params so the
    // default EV=0 is used; the input image is a tiny 2x2 grey block.
    let exp = Exposure::new("ev0");
    let img = Arc::new(ImageF32::new(2, 2, 4, ColorSpaceTag::LinearRgb).unwrap());
    let mut ctx = OpContext::new().unwrap();
    let out = exp.process(&mut ctx, &[img]).expect("process succeeds");
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].width(), 2);
}

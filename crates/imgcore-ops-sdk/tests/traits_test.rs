use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_ops_sdk::{ImageOp, MemoryInput, MemoryOutput, OpContext};
use std::sync::Arc;

#[test]
fn memory_input_passthrough_returns_self() {
    let img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
    let shared = Arc::new(img);
    let input = MemoryInput::new("test.input", Arc::clone(&shared));
    let mut ctx = OpContext::new().unwrap();
    let outs = input.process(&mut ctx, &[]).unwrap();
    assert_eq!(outs.len(), 1);
    assert_eq!(outs[0].image_id(), shared.image_id());
}

#[test]
fn memory_output_stores_last() {
    let img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
    let shared = Arc::new(img);
    let output = MemoryOutput::new("test.output");
    let mut ctx = OpContext::new().unwrap();
    let _ = output
        .process(&mut ctx, std::slice::from_ref(&shared))
        .unwrap();
    let last = output.last().unwrap().expect("output should remember");
    assert_eq!(last.image_id(), shared.image_id());
}

#[test]
fn output_without_input_fails() {
    let output = MemoryOutput::new("test.output");
    let mut ctx = OpContext::new().unwrap();
    let r = output.process(&mut ctx, &[]);
    assert!(r.is_err());
}

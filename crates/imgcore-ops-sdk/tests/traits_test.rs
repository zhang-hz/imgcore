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
    let last = output.last().expect("output should remember");
    assert_eq!(last.image_id(), shared.image_id());
}

#[test]
fn memory_output_clone_shares_state() {
    // clone_box 副本与原始节点共享同一内部槽位（T2a 依赖此行为读取执行结果）。
    let img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
    let shared = Arc::new(img);
    let output = MemoryOutput::new("test.output");
    let mut ctx = OpContext::new().unwrap();
    let _ = output
        .process(&mut ctx, std::slice::from_ref(&shared))
        .unwrap();
    let clone = output.clone();
    assert_eq!(
        clone.last().expect("clone shares state").image_id(),
        shared.image_id()
    );
    assert!(output.last().is_some());
}

#[test]
fn output_without_input_fails() {
    let output = MemoryOutput::new("test.output");
    let mut ctx = OpContext::new().unwrap();
    let r = output.process(&mut ctx, &[]);
    assert!(r.is_err());
}

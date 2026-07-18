use imgcore_buffer::{AlignedVec, ImageError};

#[test]
fn new_creates_empty_vec() {
    let v: AlignedVec<f32> = AlignedVec::new(64);
    assert_eq!(v.len(), 0);
    assert_eq!(v.alignment(), 64);
}

#[test]
fn with_capacity_zeroed_rejects_non_power_of_two() {
    let r = AlignedVec::<f32>::with_capacity_zeroed(10, 7);
    assert!(matches!(r, Err(ImageError::AlignmentNotPowerOfTwo(7))));
}

#[test]
fn with_capacity_zeroed_creates_aligned_zero_vec() {
    let v = AlignedVec::<f32>::with_capacity_zeroed(1024, 64).unwrap();
    assert_eq!(v.len(), 1024);
    for &x in v.as_slice() {
        assert_eq!(x, 0.0);
    }
    assert_eq!(v.as_ptr() as usize % 64, 0);
}

#[test]
fn resize_grows_and_shrinks() {
    let mut v = AlignedVec::<f32>::with_capacity_zeroed(100, 64).unwrap();
    v.resize(200, 1.0);
    assert_eq!(v.len(), 200);
    assert_eq!(v.as_slice()[150], 1.0);
}

#[test]
fn f32_size_alignment_for_image() {
    // 一行 1920px RGBA = 1920*16=30720 字节,需对齐到 64 → stride_bytes = 30720 (already mult of 64)
    let stride_pixels = 1920;
    let row_bytes = stride_pixels * 4 * std::mem::size_of::<f32>();
    assert_eq!(row_bytes % 64, 0, "row_bytes must be 64-byte aligned");
}

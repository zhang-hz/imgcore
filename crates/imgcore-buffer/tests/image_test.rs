use imgcore_buffer::{
    cow_clone_for_write, ColorSpaceTag, IccProfile, ImageF32, Orientation, PremultipliedAlpha,
    SharedImage,
};
use std::sync::Arc;

#[test]
fn new_zero_size_fails() {
    assert!(ImageF32::new(0, 10, 4, ColorSpaceTag::Srgb).is_err());
    assert!(ImageF32::new(10, 0, 4, ColorSpaceTag::Srgb).is_err());
}

#[test]
fn new_channels_must_be_1_3_or_4() {
    assert!(ImageF32::new(10, 10, 2, ColorSpaceTag::Srgb).is_err());
    assert!(ImageF32::new(10, 10, 5, ColorSpaceTag::Srgb).is_err());
    assert!(ImageF32::new(10, 10, 1, ColorSpaceTag::Srgb).is_ok());
    assert!(ImageF32::new(10, 10, 3, ColorSpaceTag::Srgb).is_ok());
    assert!(ImageF32::new(10, 10, 4, ColorSpaceTag::Srgb).is_ok());
}

#[test]
fn stride_is_aligned_to_64_bytes() {
    // 1920 * 4ch * 4 = 30720 bytes (already 64-aligned)
    let img = ImageF32::new(1920, 1080, 4, ColorSpaceTag::LinearRgb).unwrap();
    assert_eq!(img.stride_bytes() as usize % 64, 0);
    // 1921 * 4 * 4 = 30736 → already 64-aligned
    let img2 = ImageF32::new(1921, 1080, 4, ColorSpaceTag::LinearRgb).unwrap();
    assert_eq!(img2.stride_bytes() as usize % 64, 0);
}

#[test]
fn pixel_get_mut_round_trip() {
    let mut img = ImageF32::new(4, 3, 4, ColorSpaceTag::LinearRgb).unwrap();
    img.pixel_mut(2, 1).copy_from_slice(&[0.1, 0.2, 0.3, 0.4]);
    assert_eq!(img.pixel(2, 1), &[0.1, 0.2, 0.3, 0.4]);
}

#[test]
fn arc_shared_image_zero_copy_read() {
    let img = ImageF32::new(10, 10, 4, ColorSpaceTag::LinearRgb).unwrap();
    let s: SharedImage = Arc::new(img);
    let s2 = Arc::clone(&s);
    assert_eq!(Arc::strong_count(&s), 2);
    // 两个持有者读同一份数据
    assert_eq!(s.as_slice().len(), s2.as_slice().len());
    assert_eq!(s.as_slice(), s2.as_slice());
}

#[test]
fn cow_clone_for_write_single_owner_reuses() {
    let img = ImageF32::new(10, 10, 4, ColorSpaceTag::LinearRgb).unwrap();
    let s: SharedImage = Arc::new(img);
    let cloned = cow_clone_for_write(&s).unwrap();
    // 应该复用原图像(零拷贝),image_id 不变
    assert_eq!(cloned.image_id(), s.image_id(), "single owner 应复用原图像");
}

#[test]
fn cow_clone_for_write_multi_owner_clones() {
    let img = ImageF32::new(10, 10, 4, ColorSpaceTag::LinearRgb).unwrap();
    let s: SharedImage = Arc::new(img);
    let _s2 = Arc::clone(&s);
    let cloned = cow_clone_for_write(&s).unwrap();
    assert_eq!(Arc::strong_count(&cloned), 1);
    assert_ne!(cloned.image_id(), s.image_id(), "应产生新 image_id");
}

#[test]
fn cow_clone_for_write_preserves_metadata() {
    let mut img = ImageF32::new(10, 10, 4, ColorSpaceTag::Srgb).unwrap();
    img.set_orientation(Orientation::Rotate90);
    img.set_premultiplied_alpha(PremultipliedAlpha::Premultiplied);
    let icc = IccProfile::from_bytes(ColorSpaceTag::Srgb, vec![0u8; 16]);
    img.set_icc_profile(icc);
    let s: SharedImage = Arc::new(img);
    let _s2 = Arc::clone(&s); // force deep copy path
    let cloned = cow_clone_for_write(&s).unwrap();
    assert_eq!(cloned.orientation(), Orientation::Rotate90);
    assert_eq!(
        cloned.premultiplied_alpha(),
        PremultipliedAlpha::Premultiplied
    );
    assert!(cloned.icc_profile().is_some());
}

#[test]
fn image_serde_round_trip() {
    let mut img = ImageF32::new(4, 3, 4, ColorSpaceTag::LinearRgb).unwrap();
    img.pixel_mut(2, 1).copy_from_slice(&[0.1, 0.2, 0.3, 0.4]);
    let json = serde_json::to_string(&img).unwrap();
    let deserialized: ImageF32 = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.width(), 4);
    assert_eq!(deserialized.height(), 3);
    assert_eq!(deserialized.channels(), 4);
    assert_eq!(deserialized.color_space(), ColorSpaceTag::LinearRgb);
    assert_eq!(deserialized.pixel(2, 1), &[0.1, 0.2, 0.3, 0.4]);
    assert_eq!(deserialized.image_id(), img.image_id());
}

#[test]
fn image_id_is_unique() {
    let a = ImageF32::new(1, 1, 4, ColorSpaceTag::Srgb).unwrap();
    let b = ImageF32::new(1, 1, 4, ColorSpaceTag::Srgb).unwrap();
    assert_ne!(a.image_id(), b.image_id());
}

#[test]
fn icc_inconsistency_rejected() {
    let icc = IccProfile::from_bytes(ColorSpaceTag::DisplayP3, vec![0u8; 16]);
    let r = ImageF32::with_color_space_and_icc(10, 10, 4, ColorSpaceTag::Srgb, Some(icc));
    assert!(r.is_err(), "ICC tag 不匹配应被拒绝");
}

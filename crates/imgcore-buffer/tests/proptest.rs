use imgcore_buffer::{cow_clone_for_write, ColorSpaceTag, IccProfile, ImageF32, SharedImage};
use proptest::prelude::*;
use std::sync::Arc;

// Strategy for valid dimensions
fn small_dim() -> impl Strategy<Value = u32> {
    prop::sample::select(vec![1u32, 2, 3, 4, 8, 16, 32, 64, 100, 1920])
}

fn channel_count() -> impl Strategy<Value = u8> {
    prop::sample::select(vec![1u8, 3, 4])
}

fn color_space() -> impl Strategy<Value = ColorSpaceTag> {
    prop::sample::select(vec![
        ColorSpaceTag::Srgb,
        ColorSpaceTag::LinearRgb,
        ColorSpaceTag::DisplayP3,
        ColorSpaceTag::ProPhotoRgb,
        ColorSpaceTag::Rec2020,
        ColorSpaceTag::Rec709,
        ColorSpaceTag::Lab,
        ColorSpaceTag::Custom,
    ])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn image_f32_creation_round_trip(
        w in small_dim(),
        h in small_dim(),
        ch in channel_count(),
        cs in color_space(),
    ) {
        let img = ImageF32::new(w, h, ch, cs).unwrap();
        prop_assert_eq!(img.width(), w);
        prop_assert_eq!(img.height(), h);
        prop_assert_eq!(img.channels(), ch);
        prop_assert_eq!(img.color_space(), cs);
        prop_assert_eq!(img.stride_bytes() as usize % 64, 0);
    }

    #[test]
    fn image_f32_zero_dim_rejected(
        h in small_dim(),
        ch in channel_count(),
    ) {
        // w 固定为 0：原 `w in 0u32..10 + prop_assume!(w == 0)` 在部分种子下
        // 连续 1024 次 reject（"Too many global rejects" 偶发失败）。
        // 零宽在任一维度位置都须拒绝，w=0 与 h=0 两个方向都覆盖。
        prop_assert!(ImageF32::new(0, h, ch, ColorSpaceTag::Srgb).is_err());
        prop_assert!(ImageF32::new(h, 0, ch, ColorSpaceTag::Srgb).is_err());
    }

    #[test]
    fn image_f32_invalid_channels_rejected(ch in 0u8..=10) {
        prop_assume!(!matches!(ch, 1 | 3 | 4));
        prop_assert!(ImageF32::new(10, 10, ch, ColorSpaceTag::Srgb).is_err());
    }

    #[test]
    fn color_space_str_round_trip(cs in color_space()) {
        let s = cs.as_str();
        let parsed = s.parse::<ColorSpaceTag>().unwrap();
        prop_assert_eq!(parsed, cs);
    }

    #[test]
    fn icc_profile_round_trip(
        cs in color_space(),
        size in 16usize..512,
    ) {
        let bytes: Vec<u8> = (0..size).map(|i| (i % 256) as u8).collect();
        let profile = IccProfile::from_bytes(cs, bytes.clone());
        let serialized = profile.serialize().unwrap();
        prop_assert_eq!(serialized, bytes);
    }

    #[test]
    fn icc_empty_fails_serialize(_dummy: u8) {
        let profile = IccProfile::empty();
        prop_assert!(profile.serialize().is_err());
    }

    #[test]
    fn cow_clone_for_write_preserves_data(
        w in small_dim(),
        h in small_dim(),
        ch in channel_count(),
    ) {
        let img: SharedImage = Arc::new(ImageF32::new(w, h, ch, ColorSpaceTag::Srgb).unwrap());
        let cloned = cow_clone_for_write(&img).unwrap();
        prop_assert_eq!(cloned.width(), w);
        prop_assert_eq!(cloned.height(), h);
        prop_assert_eq!(cloned.channels(), ch);
    }

    #[test]
    fn cow_clone_single_owner_preserves_id(
        w in small_dim(),
        h in small_dim(),
        ch in channel_count(),
    ) {
        let img: SharedImage = Arc::new(ImageF32::new(w, h, ch, ColorSpaceTag::Srgb).unwrap());
        let cloned = cow_clone_for_write(&img).unwrap();
        // single owner → no clone
        prop_assert_eq!(cloned.image_id(), img.image_id());
    }

    #[test]
    fn cow_clone_multi_owner_clones(
        w in small_dim(),
        h in small_dim(),
        ch in channel_count(),
    ) {
        let img: SharedImage = Arc::new(ImageF32::new(w, h, ch, ColorSpaceTag::Srgb).unwrap());
        let _s2 = Arc::clone(&img);
        let cloned = cow_clone_for_write(&img).unwrap();
        // multi-owner → new image_id
        prop_assert_ne!(cloned.image_id(), img.image_id());
    }
}

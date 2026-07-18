use imgcore_buffer::{ColorSpaceTag, IccProfile};
use std::str::FromStr;

#[test]
fn color_space_str_round_trip() {
    for cs in [
        ColorSpaceTag::LinearRgb,
        ColorSpaceTag::Srgb,
        ColorSpaceTag::DisplayP3,
        ColorSpaceTag::ProPhotoRgb,
        ColorSpaceTag::Rec2020,
        ColorSpaceTag::Rec709,
        ColorSpaceTag::Lab,
        ColorSpaceTag::Custom,
    ] {
        let s = cs.as_str();
        let parsed = ColorSpaceTag::from_str(s).unwrap();
        assert_eq!(parsed, cs, "round-trip failed for {s}");
    }
}

#[test]
fn color_space_lcms2_name_distinguish() {
    assert_eq!(ColorSpaceTag::Lab.to_lcms2_name(), "Lab ");
    assert_eq!(ColorSpaceTag::Srgb.to_lcms2_name(), "RGB ");
    assert_eq!(ColorSpaceTag::Custom.to_lcms2_name(), "");
}

#[test]
fn icc_empty_is_empty() {
    let icc = IccProfile::empty();
    assert!(icc.is_empty());
    assert_eq!(icc.len(), 0);
}

#[test]
fn icc_serialize_empty_fails() {
    let icc = IccProfile::empty();
    let r = icc.serialize();
    assert!(r.is_err());
}

#[test]
fn icc_from_bytes_not_empty() {
    let icc = IccProfile::from_bytes(ColorSpaceTag::Srgb, vec![0u8; 128]);
    assert!(!icc.is_empty());
    assert_eq!(icc.len(), 128);
}

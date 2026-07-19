use chrono::Duration;
use imgcore_meta::{ExifValue, MetaDataBag};

#[test]
fn test_exif_tag_roundtrip() {
    let mut bag = MetaDataBag::new();
    bag.exif
        .tags
        .insert("Artist".into(), ExifValue::Text("Test".into()));
    let artist = bag.exif.tags.get("Artist").unwrap().to_string();
    assert_eq!(artist, "Test");
}

#[test]
fn test_time_shift() {
    let mut bag = MetaDataBag::new();
    bag.exif.tags.insert(
        "DateTimeOriginal".into(),
        ExifValue::Text("2024-01-15 10:30:00".into()),
    );
    imgcore_io::time::apply_time_shift(&mut bag, Duration::hours(3));
    assert_eq!(
        bag.exif.tags["DateTimeOriginal"].to_string(),
        "2024-01-15 13:30:00"
    );
}

#[test]
fn test_negative_time_shift() {
    let mut bag = MetaDataBag::new();
    bag.exif.tags.insert(
        "DateTimeOriginal".into(),
        ExifValue::Text("2024-06-15 08:00:00".into()),
    );
    imgcore_io::time::apply_time_shift(&mut bag, Duration::hours(-5));
    assert_eq!(
        bag.exif.tags["DateTimeOriginal"].to_string(),
        "2024-06-15 03:00:00"
    );
}

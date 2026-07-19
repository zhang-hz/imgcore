use chrono::{Duration, Utc};
use imgcore_io::time::apply_time_shift;
use imgcore_meta::{EditRecord, ExifValue, MetaDataBag};

// ── EXIF DateTimeOriginal roundtrip ───────────────────────────

#[test]
fn test_exif_datetimeoriginal_roundtrip() {
    let mut bag = MetaDataBag::new();
    bag.exif.tags.insert(
        "DateTimeOriginal".into(),
        ExifValue::Text("2024-06-15 08:30:00".into()),
    );

    // Read back via Display
    let value = bag.exif.tags.get("DateTimeOriginal").unwrap();
    assert_eq!(value.to_string(), "2024-06-15 08:30:00");

    // Update
    bag.exif.tags.insert(
        "DateTimeOriginal".into(),
        ExifValue::Text("2024-06-15 09:00:00".into()),
    );
    let updated = bag.exif.tags.get("DateTimeOriginal").unwrap();
    assert_eq!(updated.to_string(), "2024-06-15 09:00:00");
}

#[test]
fn test_exif_datetime_serialize() {
    let mut bag = MetaDataBag::new();
    bag.exif.tags.insert(
        "DateTimeOriginal".into(),
        ExifValue::Text("2024-12-25 00:00:00".into()),
    );

    let json = serde_json::to_string(&bag).expect("serialize MetaDataBag");
    let deserialized: MetaDataBag = serde_json::from_str(&json).expect("deserialize MetaDataBag");
    assert_eq!(
        deserialized
            .exif
            .tags
            .get("DateTimeOriginal")
            .unwrap()
            .to_string(),
        "2024-12-25 00:00:00"
    );
}

// ── GPS coordinate write/read ─────────────────────────────────

#[test]
fn test_gps_coordinate_write_read() {
    let mut bag = MetaDataBag::new();

    // Store GPS coordinates as EXIF tags (standard EXIF GPS fields)
    bag.exif
        .tags
        .insert("GPSLatitude".into(), ExifValue::Text("48,51,29".into()));
    bag.exif
        .tags
        .insert("GPSLatitudeRef".into(), ExifValue::Text("N".into()));
    bag.exif
        .tags
        .insert("GPSLongitude".into(), ExifValue::Text("2,17,0".into()));
    bag.exif
        .tags
        .insert("GPSLongitudeRef".into(), ExifValue::Text("E".into()));

    // Verify values
    assert_eq!(
        bag.exif.tags.get("GPSLatitude").unwrap().to_string(),
        "48,51,29"
    );
    assert_eq!(
        bag.exif.tags.get("GPSLatitudeRef").unwrap().to_string(),
        "N"
    );
    assert_eq!(
        bag.exif.tags.get("GPSLongitude").unwrap().to_string(),
        "2,17,0"
    );
    assert_eq!(
        bag.exif.tags.get("GPSLongitudeRef").unwrap().to_string(),
        "E"
    );
}

#[test]
fn test_gps_negative_coordinates() {
    let mut bag = MetaDataBag::new();
    bag.exif
        .tags
        .insert("GPSLatitude".into(), ExifValue::Text("33,51,30".into()));
    bag.exif
        .tags
        .insert("GPSLatitudeRef".into(), ExifValue::Text("S".into()));
    bag.exif
        .tags
        .insert("GPSLongitude".into(), ExifValue::Text("73,58,0".into()));
    bag.exif
        .tags
        .insert("GPSLongitudeRef".into(), ExifValue::Text("W".into()));

    assert_eq!(
        bag.exif.tags.get("GPSLatitudeRef").unwrap().to_string(),
        "S"
    );
    assert_eq!(
        bag.exif.tags.get("GPSLongitudeRef").unwrap().to_string(),
        "W"
    );
}

// ── IPTC keywords write/read ──────────────────────────────────

#[test]
fn test_iptc_keywords_write_read() {
    let mut bag = MetaDataBag::new();
    bag.iptc
        .fields
        .insert("Keywords".into(), "landscape, sunset, travel".into());
    bag.iptc
        .fields
        .insert("By-line".into(), "Test Photographer".into());
    bag.iptc
        .fields
        .insert("CopyrightNotice".into(), "Copyright 2024".into());

    assert_eq!(
        bag.iptc.fields.get("Keywords").unwrap(),
        "landscape, sunset, travel"
    );
    assert_eq!(bag.iptc.fields.get("By-line").unwrap(), "Test Photographer");
    assert_eq!(
        bag.iptc.fields.get("CopyrightNotice").unwrap(),
        "Copyright 2024"
    );
}

#[test]
fn test_iptc_serialize_deserialize() {
    let mut bag = MetaDataBag::new();
    bag.iptc.fields.insert("Keywords".into(), "test".into());
    bag.iptc
        .fields
        .insert("ObjectName".into(), "Photo Title".into());

    let json = serde_json::to_string(&bag).expect("serialize");
    let deserialized: MetaDataBag = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(deserialized.iptc.fields.get("Keywords").unwrap(), "test");
    assert_eq!(
        deserialized.iptc.fields.get("ObjectName").unwrap(),
        "Photo Title"
    );
}

// ── TimeShift +3h verification ────────────────────────────────

#[test]
fn test_timeshift_positive_3h() {
    let mut bag = MetaDataBag::new();
    bag.exif.tags.insert(
        "DateTimeOriginal".into(),
        ExifValue::Text("2024-01-15 10:30:00".into()),
    );
    bag.exif.tags.insert(
        "DateTimeDigitized".into(),
        ExifValue::Text("2024-01-15 10:30:00".into()),
    );

    apply_time_shift(&mut bag, Duration::hours(3));

    assert_eq!(
        bag.exif.tags["DateTimeOriginal"].to_string(),
        "2024-01-15 13:30:00"
    );
    assert_eq!(
        bag.exif.tags["DateTimeDigitized"].to_string(),
        "2024-01-15 13:30:00"
    );
}

#[test]
fn test_timeshift_negative_5h() {
    let mut bag = MetaDataBag::new();
    bag.exif.tags.insert(
        "DateTimeOriginal".into(),
        ExifValue::Text("2024-06-15 08:00:00".into()),
    );

    apply_time_shift(&mut bag, Duration::hours(-5));

    assert_eq!(
        bag.exif.tags["DateTimeOriginal"].to_string(),
        "2024-06-15 03:00:00"
    );
}

#[test]
fn test_timeshift_crosses_midnight() {
    let mut bag = MetaDataBag::new();
    bag.exif.tags.insert(
        "DateTimeOriginal".into(),
        ExifValue::Text("2024-01-01 23:00:00".into()),
    );

    apply_time_shift(&mut bag, Duration::hours(3));

    assert_eq!(
        bag.exif.tags["DateTimeOriginal"].to_string(),
        "2024-01-02 02:00:00"
    );
}

// ── Multiple edit history entries ─────────────────────────────

#[test]
fn test_edit_history_multiple_entries() {
    let mut bag = MetaDataBag::new();

    bag.append_edit(EditRecord::new(
        "crop",
        serde_json::json!({"x": 0, "y": 0, "w": 4000, "h": 3000}),
        serde_json::json!({"x": 100, "y": 100, "w": 3800, "h": 2800}),
    ));

    bag.append_edit(EditRecord::new(
        "exposure",
        serde_json::json!({"ev": 0.0}),
        serde_json::json!({"ev": 0.7}),
    ));

    bag.append_edit(EditRecord::new(
        "white_balance",
        serde_json::json!({"temp": 5500, "tint": 0}),
        serde_json::json!({"temp": 6200, "tint": 5}),
    ));

    assert_eq!(bag.edit_history.len(), 3);

    // Verify records are in order and have timestamps
    assert_eq!(bag.edit_history[0].op_id, "crop");
    assert_eq!(bag.edit_history[1].op_id, "exposure");
    assert_eq!(bag.edit_history[2].op_id, "white_balance");

    // Check that timestamps are set (not the default epoch)
    assert!(
        bag.edit_history[0].timestamp > Utc::now() - chrono::Duration::hours(1),
        "timestamp should be recent"
    );
}

#[test]
fn test_edit_history_serialize() {
    let mut bag = MetaDataBag::new();
    bag.append_edit(EditRecord::new(
        "rotate",
        serde_json::json!({"angle": 0}),
        serde_json::json!({"angle": 90}),
    ));

    let json = serde_json::to_string(&bag).expect("serialize");
    let deserialized: MetaDataBag = serde_json::from_str(&json).expect("deserialize");

    assert_eq!(deserialized.edit_history.len(), 1);
    assert_eq!(deserialized.edit_history[0].op_id, "rotate");
    assert_eq!(
        deserialized.edit_history[0]
            .params_before
            .get("angle")
            .and_then(|v| v.as_i64()),
        Some(0)
    );
    assert_eq!(
        deserialized.edit_history[0]
            .params_after
            .get("angle")
            .and_then(|v| v.as_i64()),
        Some(90)
    );
}

#[test]
fn test_edit_history_clear() {
    let mut bag = MetaDataBag::new();
    bag.append_edit(EditRecord::new(
        "exposure",
        serde_json::json!({"ev": 0.0}),
        serde_json::json!({"ev": 1.0}),
    ));
    assert_eq!(bag.edit_history.len(), 1);

    bag.clear_history();
    assert!(bag.edit_history.is_empty());
}

#![allow(clippy::all)]
use chrono::{Duration, NaiveDateTime};
use imgcore_meta::{ExifValue, MetaDataBag};

/// Apply a time offset to all EXIF DateTime fields.
pub fn apply_time_shift(meta: &mut MetaDataBag, delta: Duration) {
    for field_name in &["DateTimeOriginal", "DateTimeDigitized", "DateTime"] {
        if let Some(ExifValue::Text(ref mut s)) = meta.exif.tags.get_mut(*field_name) {
            if let Ok(dt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S") {
                let shifted = dt + delta;
                *s = shifted.format("%Y-%m-%d %H:%M:%S").to_string();
            }
        }
    }
}

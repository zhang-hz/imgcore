use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Exif tag values, stored in an untagged serde enum.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExifValue {
    /// A text/string value.
    Text(String),
    /// An integer value.
    Integer(i64),
    /// A floating-point value.
    Float(f64),
    /// Raw bytes, base64-encoded by serde when serializing to JSON.
    RawBytes(Vec<u8>),
}

/// Container for Exif metadata tags.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExifData {
    /// Map of tag keys (e.g. `"EXIF_DateTimeOriginal"`) to their values.
    pub tags: BTreeMap<String, ExifValue>,
}

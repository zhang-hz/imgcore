use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Exif tag values, stored in an untagged serde enum.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExifValue {
    Text(String),
    Integer(i64),
    Float(f64),
    /// Raw bytes, base64-encoded by serde when serializing to JSON.
    RawBytes(Vec<u8>),
}

/// Container for Exif metadata tags.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExifData {
    pub tags: BTreeMap<String, ExifValue>,
}

use std::collections::BTreeMap;
use std::fmt;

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

impl fmt::Display for ExifValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExifValue::Text(s) => write!(f, "{}", s),
            ExifValue::Integer(i) => write!(f, "{}", i),
            ExifValue::Float(n) => write!(f, "{}", n),
            ExifValue::RawBytes(bytes) => {
                for b in bytes {
                    write!(f, "{:02X}", b)?;
                }
                Ok(())
            }
        }
    }
}

/// Container for Exif metadata tags.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExifData {
    /// Map of tag keys (e.g. `"EXIF_DateTimeOriginal"`) to their values.
    pub tags: BTreeMap<String, ExifValue>,
}

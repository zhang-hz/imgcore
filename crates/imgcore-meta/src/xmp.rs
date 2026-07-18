use serde::{Deserialize, Serialize};

/// Container for XMP metadata stored as raw XML.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct XmpData {
    pub raw_xml: Option<String>,
}

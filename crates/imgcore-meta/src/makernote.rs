use serde::{Deserialize, Serialize};

/// Container for camera maker-note metadata.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MakerNoteData {
    pub manufacturer: Option<String>,
    pub raw_bytes: Vec<u8>,
}

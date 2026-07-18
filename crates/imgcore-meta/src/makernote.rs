use serde::{Deserialize, Serialize};

/// Container for camera maker-note metadata.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MakerNoteData {
    /// Camera manufacturer name (e.g. `"Canon"`, `"Nikon"`).
    pub manufacturer: Option<String>,
    /// Raw maker-note bytes from the image file.
    pub raw_bytes: Vec<u8>,
}

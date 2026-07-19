use std::collections::BTreeSet;

use imgcore_buffer::Orientation;
use serde::{Deserialize, Serialize};

use crate::{
    edit_record::EditRecord, exif::ExifData, iptc::IptcData, makernote::MakerNoteData, xmp::XmpData,
};

/// Error type for metadata validation.
#[derive(Debug, Clone, thiserror::Error)]
pub enum MetaError {
    #[error("rating {0} is out of range (-1..=5)")]
    RatingOutOfRange(i8),
}

/// A bag of all metadata associated with an image asset.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MetaDataBag {
    /// EXIF image orientation.
    pub orientation: Orientation,
    /// EXIF metadata tags.
    pub exif: ExifData,
    /// IPTC metadata fields.
    pub iptc: IptcData,
    /// XMP metadata as raw XML.
    pub xmp: XmpData,
    /// Camera maker-note data.
    pub makernote: MakerNoteData,
    /// History of edit operations applied to the image.
    pub edit_history: Vec<EditRecord>,
    /// User-defined tags (set of unique strings).
    pub user_tags: BTreeSet<String>,
    /// Rating value (-1 = unrated, 0..=5 = rated).
    pub rating: i8,
}

impl MetaDataBag {
    pub fn new() -> Self {
        Self::default()
    }

    /// Validate that rating is in the range -1..=5.
    pub fn validate_rating(&self) -> Result<(), MetaError> {
        if !(-1..=5).contains(&self.rating) {
            return Err(MetaError::RatingOutOfRange(self.rating));
        }
        Ok(())
    }

    /// Insert a user tag (duplicates are ignored by BTreeSet).
    pub fn add_tag(&mut self, t: String) {
        self.user_tags.insert(t);
    }

    /// Append an edit record to the history.
    pub fn append_edit(&mut self, e: EditRecord) {
        self.edit_history.push(e);
    }

    /// Clear all edit history.
    pub fn clear_history(&mut self) {
        self.edit_history.clear();
    }
}

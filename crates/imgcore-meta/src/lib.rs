//! imgcore-meta: metadata types for image assets (EXIF, IPTC, XMP, maker notes).
//!
//! This crate defines the data structures used to represent and manipulate
//! image metadata, including EXIF tags, IPTC fields, XMP XML, maker-note
//! data, edit history records, and user tags.

pub mod bag;
pub mod edit_record;
pub mod exif;
pub mod iptc;
pub mod makernote;
pub mod xmp;

pub use bag::{MetaDataBag, MetaError};
pub use edit_record::EditRecord;
pub use exif::{ExifData, ExifValue};
pub use iptc::IptcData;
pub use makernote::MakerNoteData;
pub use xmp::XmpData;

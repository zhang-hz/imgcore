use imgcore_meta::{MakerNoteData, MetaDataBag};

/// Preserve MakerNote bytes when roundtripping.
pub fn preserve_makernote(meta: &mut MetaDataBag, raw: &[u8], manufacturer: &str) {
    meta.makernote = MakerNoteData {
        manufacturer: Some(manufacturer.to_string()),
        raw_bytes: raw.to_vec(),
    };
}

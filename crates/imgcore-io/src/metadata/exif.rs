use imgcore_meta::{ExifData, ExifValue, MetaDataBag};
use std::path::Path;

use crate::IoResult;

/// Read EXIF data from a JPEG/RAW file.
pub fn read_exif(path: &Path) -> IoResult<ExifData> {
    use exif::Reader;

    let file = std::fs::File::open(path)?;
    let mut buf = std::io::BufReader::new(file);
    let exif = Reader::new()
        .read_from_container(&mut buf)
        .map_err(|e| crate::IoError::Decode {
            format: "exif",
            reason: e.to_string(),
        })?;
    let mut data = ExifData::default();
    for field in exif.fields() {
        let name = field.tag.to_string();
        let value = field.display_value().to_string();
        data.tags.insert(name, ExifValue::Text(value));
    }
    Ok(data)
}

/// Write EXIF data back to a MetaDataBag (for JPEG output).
pub fn write_exif(meta: &mut MetaDataBag, exif: &ExifData) {
    // Only write our known fields
    meta.exif.tags.extend(exif.tags.clone());
}

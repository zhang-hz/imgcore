use imgcore_meta::{IptcData, MetaDataBag};
use std::path::Path;

/// Read IPTC metadata from a file.
pub fn read_iptc(_path: &Path) -> IptcData {
    // IPTC is typically embedded in JPEG APP13 marker
    // For SP2, provide a stub that returns empty data
    IptcData::default()
}

/// Write IPTC metadata.
pub fn write_iptc(meta: &mut MetaDataBag, iptc: &IptcData) {
    meta.iptc = iptc.clone();
}

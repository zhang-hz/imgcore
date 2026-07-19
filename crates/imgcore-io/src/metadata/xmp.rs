use imgcore_meta::{MetaDataBag, XmpData};

/// Read XMP metadata.
pub fn read_xmp(_xml: &str) -> XmpData {
    XmpData {
        raw_xml: Some(_xml.to_string()),
    }
}

/// Write XMP metadata.
pub fn write_xmp(meta: &mut MetaDataBag, xmp: &XmpData) {
    meta.xmp = xmp.clone();
}

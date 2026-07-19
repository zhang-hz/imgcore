use imgcore_io::format::FormatDetector;

#[test]
fn detect_nef_heuristic() {
    // Simulate a TIFF file with Nikon markers
    let mut buf = vec![0u8; 16];
    buf[0..4].copy_from_slice(b"II*\x00");
    buf[8] = 0x10; // IFD0 count
    buf[12] = 0x4E; // Nikon maker note heuristic
    let result = FormatDetector::detect(&buf);
    assert_eq!(
        result,
        Some("nef"),
        "Nikon NEF should be detected with heuristic"
    );
}

#[test]
fn detect_arw_heuristic() {
    // Simulate a TIFF file with Sony ARW markers
    let mut buf = vec![0u8; 16];
    buf[0..4].copy_from_slice(b"II*\x00");
    buf[8] = 0x10; // IFD0 count
    buf[12] = 0x10; // Sony ARW heuristic
    let result = FormatDetector::detect(&buf);
    assert_eq!(
        result,
        Some("arw"),
        "Sony ARW should be detected with heuristic"
    );
}

#[test]
fn detect_tiff_fallback() {
    // Generic TIFF without any camera maker marker
    let mut buf = vec![0u8; 16];
    buf[0..4].copy_from_slice(b"II*\x00");
    buf[8] = 0x05; // IFD0 count < 8, so falls through
    let result = FormatDetector::detect(&buf);
    assert_eq!(
        result,
        Some("tiff"),
        "Generic TIFF should be returned for unmatched TIFF(le)"
    );
}

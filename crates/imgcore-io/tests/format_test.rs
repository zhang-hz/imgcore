use imgcore_io::format::FormatDetector;

/// F21 修复：NEF 判据改为相机品牌字符串（"Nikon"），
/// 旧的 data[12]（type 字段）判据已废弃。
#[test]
fn detect_nef_heuristic() {
    // Simulate a TIFF file with Nikon markers
    let mut buf = vec![0u8; 32];
    buf[0..4].copy_from_slice(b"II*\x00");
    buf[8] = 0x10; // IFD0 count
    buf[24..29].copy_from_slice(b"Nikon");
    let result = FormatDetector::detect(&buf);
    assert_eq!(
        result,
        Some("nef"),
        "Nikon NEF should be detected via brand string"
    );
}

/// F21 修复：ARW 判据改为相机品牌字符串（"SONY"）。
#[test]
fn detect_arw_heuristic() {
    // Simulate a TIFF file with Sony ARW markers
    let mut buf = vec![0u8; 32];
    buf[0..4].copy_from_slice(b"II*\x00");
    buf[8] = 0x10; // IFD0 count
    buf[24..28].copy_from_slice(b"SONY");
    let result = FormatDetector::detect(&buf);
    assert_eq!(
        result,
        Some("arw"),
        "Sony ARW should be detected via brand string"
    );
}

/// F21 回归：旧启发式把 type 字段当 tag 低字节，普通 TIFF
/// （data[12]==0x4E 或 0x10）会被误判为 NEF/ARW——必须回落 tiff。
#[test]
fn detect_plain_tiff_not_misclassified_as_nef_arw() {
    for byte12 in [0x4Eu8, 0x10, 0x01] {
        let mut buf = vec![0u8; 16];
        buf[0..4].copy_from_slice(b"II*\x00");
        buf[8] = 0x10; // IFD0 count >= 8
        buf[12] = byte12; // type 字段（旧判据误读位置）
        let result = FormatDetector::detect(&buf);
        assert_eq!(
            result,
            Some("tiff"),
            "普通 TIFF（data[12]={byte12:#04x}）不应被误判为 NEF/ARW"
        );
    }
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

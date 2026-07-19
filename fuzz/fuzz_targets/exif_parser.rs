#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // EXIF data is binary, parse with kamadak-exif
    let mut buf = std::io::Cursor::new(data);
    let _ = exif::Reader::new().read_from_container(&mut buf);
});
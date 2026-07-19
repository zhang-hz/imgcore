#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Convert arbitrary bytes to a lossy string and feed it to the CubeLUT parser.
    // The parser should reject invalid input without panicking.
    let s = String::from_utf8_lossy(data);
    let _ = imgcore_color::CubeLut::parse(&s);
});

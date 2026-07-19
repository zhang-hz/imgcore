#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Exercise the magic-byte-based format detector with arbitrary bytes.
    // This should never panic even on completely random input.
    let _ = imgcore_io::FormatDetector::detect(data);
});

#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Try to interpret as ICC profile bytes
    if let Ok(profile) = lcms2::Profile::new_icc(data) {
        // lcms2 v6's `info` takes (InfoType, Locale). Pulling just the
        // Description is enough to exercise the parser without panicking on
        // malformed profiles.
        let _ = profile.info(lcms2::InfoType::Description, lcms2::Locale::new("en_US"));
    }
});
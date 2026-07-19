#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Try to interpret the fuzz input as an ICC profile.
    // lcms2::Profile::new_icc handles malformed data gracefully.
    if let Ok(profile) = lcms2::Profile::new_icc(data) {
        let _ = profile.info(lcms2::InfoType::Description, lcms2::Locale::new("en_US"));
    }
});

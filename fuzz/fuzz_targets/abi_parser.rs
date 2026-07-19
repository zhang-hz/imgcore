#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Try to parse as JSON, then attempt to interpret as plugin descriptor
    if let Ok(value) = serde_json::from_slice::<serde_json::Value>(data) {
        if let Some(arr) = value.get("function_names").and_then(|v| v.as_array()) {
            // Just check it doesn't panic when iterating
            let _ = arr.len();
        }
    }
});
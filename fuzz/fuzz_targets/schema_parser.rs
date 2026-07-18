#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(schema) = serde_json::from_slice::<serde_json::Value>(data) else { return };
    let v = serde_json::json!({});
    let _ = imgcore_schema::validate(&schema, &v);
});

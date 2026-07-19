#![allow(unused_imports, unused_variables, dead_code)]
use imgcore_state::{GpsProvider, RawEngine, Settings};

#[test]
fn test_settings_default() {
    let s = Settings::default();
    assert_eq!(s.smart_debounce_ms, 100);
    assert_eq!(s.gps_provider, GpsProvider::None);
    assert_eq!(s.raw_engine, RawEngine::LibRaw);
    assert_eq!(s.default_output_format, "jxl");
}

#[test]
fn test_settings_serde_roundtrip() {
    let s = Settings::default();
    let json = serde_json::to_string(&s).expect("serialize");
    let s2: Settings = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(s, s2);
}

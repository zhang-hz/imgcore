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

#[test]
fn test_backward_compat_settings() {
    // Old format JSON without V2 fields
    let json = r#"{
        "gps_provider": "none",
        "gps_api_keys": {},
        "smart_debounce_ms": 100,
        "thumbnail_cache_mb": 100,
        "raw_engine": "lib_raw",
        "default_output_format": "jxl",
        "default_output_dir": null,
        "default_jxl_effort": 7,
        "default_jxl_distance": 1.0,
        "default_avif_quality": 90,
        "default_heif_quality": 90
    }"#;
    let settings: Settings = serde_json::from_str(json).expect("old Settings should deserialize");
    assert!(settings.theme.is_none());
    assert!(settings.language.is_none());
    assert!(settings.preview_cache_mb.is_none());
    assert!(settings.auto_clear_cache.is_none());
    assert!(settings.worker_threads.is_none());
    assert!(settings.gpu_acceleration.is_none());
    assert!(settings.default_jpeg_quality.is_none());
    assert!(settings.plugin_directory.is_none());
    assert!(settings.log_level.is_none());
    assert!(settings.max_log_size_mb.is_none());
}

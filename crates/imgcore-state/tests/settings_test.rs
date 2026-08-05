use imgcore_state::{GpsProvider, RawEngine, Settings, SettingsPatch};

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

/// 合并载荷（审计 F15）：前端只发送管理字段时，缺失字段落到 None，
/// null 与缺失等价（"未提供"）。
#[test]
fn test_settings_patch_partial_deserialize() {
    let json = r#"{ "theme": "light" }"#;
    let patch: SettingsPatch = serde_json::from_str(json).expect("partial payload should parse");
    assert_eq!(patch.theme.as_deref(), Some("light"));
    assert!(patch.worker_threads.is_none());
    assert!(patch.gps_api_keys.is_none());
    assert!(patch.default_output_format.is_none());

    let json = r#"{ "theme": "dark", "worker_threads": null }"#;
    let patch: SettingsPatch = serde_json::from_str(json).expect("null payload should parse");
    assert_eq!(patch.theme.as_deref(), Some("dark"));
    assert!(patch.worker_threads.is_none(), "null = 未提供");
}

/// merge 只覆盖载荷中出现的字段，未提供的 gps_api_keys / v2 配置 /
/// 输出格式等全部保留（审计 F15 的核心回归）。
#[test]
fn test_settings_merge_keeps_unprovided_fields() {
    let mut s = Settings::default();
    s.gps_api_keys.insert(GpsProvider::Google, "secret".into());
    s.worker_threads = Some(8);
    s.log_level = Some("debug".into());
    s.default_output_format = "avif".into();
    s.default_output_dir = Some("/out".into());

    // 载荷只含 theme（模拟前端仅保存管理字段）
    let patch: SettingsPatch =
        serde_json::from_str(r#"{ "theme": "dark" }"#).expect("parse patch");
    s.merge(&patch);

    assert_eq!(s.theme.as_deref(), Some("dark"));
    assert_eq!(
        s.gps_api_keys.get(&GpsProvider::Google).map(String::as_str),
        Some("secret")
    );
    assert_eq!(s.worker_threads, Some(8));
    assert_eq!(s.log_level.as_deref(), Some("debug"));
    assert_eq!(s.default_output_format, "avif");
    assert_eq!(s.default_output_dir.as_deref(), Some(std::path::Path::new("/out")));
}

/// 旧前端载荷携带的 null v2 字段不再清空现值（null = 未提供）。
#[test]
fn test_settings_merge_null_preserves_current() {
    let mut s = Settings::default();
    s.worker_threads = Some(4);
    s.gpu_acceleration = Some(true);
    s.preview_cache_mb = Some(512);

    let patch: SettingsPatch = serde_json::from_str(
        r#"{ "theme": "dark", "worker_threads": null, "gpu_acceleration": null, "preview_cache_mb": null }"#,
    )
    .expect("parse patch");
    s.merge(&patch);

    assert_eq!(s.worker_threads, Some(4));
    assert_eq!(s.gpu_acceleration, Some(true));
    assert_eq!(s.preview_cache_mb, Some(512));
    assert_eq!(s.theme.as_deref(), Some("dark"));
}

/// merge 覆盖载荷中出现的字段（普通字段与 v2 Option 字段）。
#[test]
fn test_settings_merge_overwrites_provided_fields() {
    let mut s = Settings::default();
    let patch = SettingsPatch {
        smart_debounce_ms: Some(250),
        thumbnail_cache_mb: Some(200),
        worker_threads: Some(6),
        max_log_size_mb: Some(64),
        ..Default::default()
    };
    s.merge(&patch);
    assert_eq!(s.smart_debounce_ms, 250);
    assert_eq!(s.thumbnail_cache_mb, 200);
    assert_eq!(s.worker_threads, Some(6));
    assert_eq!(s.max_log_size_mb, Some(64));
    // 未提供字段保持默认
    assert_eq!(s.default_jxl_effort, 7);
    assert!(s.log_level.is_none());
}

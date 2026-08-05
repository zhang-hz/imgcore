//! F30/F09 回归：system 命令纯逻辑部分。
//!
//! - F30：system_info 的 total_mb 不再硬编码 0（system_memory_mb 读取
//!   /proc/meminfo，Linux 上必须返回真实总量）。
//! - F09：system_geocode 不再恒 not_implemented——resolve_provider 按
//!   settings 解析服务商（无 key 返回明确错误），validate_geocode_request
//!   校验参数契约。命令薄层（tauri::State 上下文）由 E2E 覆盖。

#![cfg(feature = "tauri-backend")]

use imgcore_state::{GpsProvider, Settings};
use imgcore_tui::commands::system::{resolve_provider, system_memory_mb, validate_geocode_request, GeocodeRequest};
use std::collections::HashMap;

/// F30 回归：Linux 下必须读到真实内存总量（此前恒 0，状态栏显示 x / 0 GB）。
/// 非 Linux（无 /proc/meminfo）如实返回 (0,0)，跳过断言不伪造。
#[test]
fn system_memory_mb_reads_real_total_on_linux() {
    let (total_mb, available_mb) = system_memory_mb();
    if std::path::Path::new("/proc/meminfo").exists() {
        assert!(total_mb > 0, "Linux 下 total_mb 必须 > 0，实际 {total_mb}");
        // used = total - available 不应大于 total（saturating 兜底已在命令内）
        assert!(available_mb <= total_mb, "available {available_mb} 不得大于 total {total_mb}");
    } else {
        assert_eq!((total_mb, available_mb), (0, 0), "非 Linux 如实返回 0");
    }
}

fn settings_with(provider: GpsProvider, key: Option<&str>) -> Settings {
    let mut s = Settings::default();
    s.gps_provider = provider;
    if let Some(k) = key {
        let mut keys: HashMap<GpsProvider, String> = HashMap::new();
        keys.insert(provider, k.to_string());
        s.gps_api_keys = keys;
    }
    s
}

/// F09 回归：未配置 provider → 明确错误（不再是误导性的 not_implemented）。
#[test]
fn resolve_provider_without_provider_is_error() {
    let s = settings_with(GpsProvider::None, None);
    let err = resolve_provider(&s).err().expect("必须返回错误");
    assert_eq!(err.code, "gps_provider_not_configured");
    assert!(err.message.contains("GPS provider"));
}

/// F09 回归：provider 已配置但缺 key → 明确说明需配置 key 的错误。
#[test]
fn resolve_provider_missing_key_is_error() {
    for provider in [GpsProvider::Google, GpsProvider::Baidu, GpsProvider::Gaode] {
        let s = settings_with(provider, None);
        let err = resolve_provider(&s).err().expect("必须返回错误");
        assert_eq!(err.code, "gps_api_key_not_configured", "{provider:?}");
        assert!(err.message.contains("API key"), "{err:?}");
    }
}

/// F09 回归：provider 与 key 齐备 → 返回对应 provider 实例（不触发网络）。
#[test]
fn resolve_provider_with_key_returns_matching_provider() {
    let s = settings_with(GpsProvider::Google, Some("k"));
    let p = resolve_provider(&s).expect("google + key 必须解析成功");
    assert_eq!(p.name(), "google");

    let s = settings_with(GpsProvider::Baidu, Some("k"));
    let p = resolve_provider(&s).expect("baidu + key 必须解析成功");
    assert_eq!(p.name(), "baidu");

    let s = settings_with(GpsProvider::Gaode, Some("k"));
    let p = resolve_provider(&s).expect("gaode + key 必须解析成功");
    assert_eq!(p.name(), "gaode");
}

/// F09：空白 key 视为未配置。
#[test]
fn resolve_provider_blank_key_is_error() {
    let s = settings_with(GpsProvider::Google, Some("  "));
    let err = resolve_provider(&s).err().expect("空白 key 必须报错");
    assert_eq!(err.code, "gps_api_key_not_configured");
}

/// F09：请求参数契约——reverse 缺坐标、forward 缺地址、未知 mode 均拒绝。
#[test]
fn validate_geocode_request_rejects_bad_params() {
    let reverse_no_coords = GeocodeRequest {
        mode: "reverse".into(),
        lat: None,
        lon: None,
        address: None,
    };
    assert_eq!(
        validate_geocode_request(&reverse_no_coords).unwrap_err().code,
        "invalid_request"
    );

    // 缺 lon
    let reverse_partial = GeocodeRequest {
        mode: "reverse".into(),
        lat: Some(39.9),
        lon: None,
        address: None,
    };
    assert!(validate_geocode_request(&reverse_partial).is_err());

    // forward 缺地址 / 空白地址
    for addr in [None, Some("   ".to_string()), Some(String::new())] {
        let is_blank = addr
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .is_empty();
        assert!(is_blank, "夹具本身必须是空白地址");
        let forward = GeocodeRequest {
            mode: "forward".into(),
            lat: None,
            lon: None,
            address: addr,
        };
        assert!(validate_geocode_request(&forward).is_err(), "空白地址应拒绝");
    }

    // 未知 mode
    let unknown = GeocodeRequest {
        mode: "fly".into(),
        lat: None,
        lon: None,
        address: Some("x".into()),
    };
    let err = validate_geocode_request(&unknown).unwrap_err();
    assert_eq!(err.code, "invalid_request");
    assert!(err.message.contains("unknown geocode mode"));
}

/// F09：合法请求通过校验。
#[test]
fn validate_geocode_request_accepts_valid() {
    let reverse = GeocodeRequest {
        mode: "reverse".into(),
        lat: Some(39.9042),
        lon: Some(116.4074),
        address: None,
    };
    assert!(validate_geocode_request(&reverse).is_ok());

    let forward = GeocodeRequest {
        mode: "forward".into(),
        lat: None,
        lon: None,
        address: Some("北京天安门".into()),
    };
    assert!(validate_geocode_request(&forward).is_ok());
}

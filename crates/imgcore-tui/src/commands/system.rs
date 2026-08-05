use crate::api_err;
use crate::error::{ApiError, ApiResult};
use crate::AppStateWrapper;
use serde::Deserialize;
use serde_json::json;
use std::sync::OnceLock;
use std::time::Instant;
use tauri::State;

static START_TIME: OnceLock<Instant> = OnceLock::new();

fn uptime_secs() -> u64 {
    START_TIME.get_or_init(Instant::now).elapsed().as_secs()
}

#[tauri::command]
pub async fn system_ping() -> ApiResult<serde_json::Value> {
    Ok(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "uptime_sec": uptime_secs(),
    }))
}

/// 当前进程 RSS（/proc/self/status VmRSS，Linux）。非 Linux 或读取失败
/// 返回 0（如实上报，不伪造）。
fn process_mb() -> u64 {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return 0;
    };
    status
        .lines()
        .find(|l| l.starts_with("VmRSS:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|v| v.parse::<u64>().ok())
        .map(|kb| kb / 1024)
        .unwrap_or(0)
}

/// 系统内存总量与可用量（/proc/meminfo 的 MemTotal/MemAvailable，Linux，
/// 单位 MB）。非 Linux 或读取失败返回 (0, 0)——如实上报，不伪造。
/// 审计 F30：修复 hardcode total_mb=0/used_mb=0 导致状态栏恒显 "x / 0 GB"。
pub fn system_memory_mb() -> (u64, u64) {
    let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") else {
        return (0, 0);
    };
    let mut total = 0u64;
    let mut available = 0u64;
    for line in meminfo.lines() {
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("MemTotal:") => total = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0) / 1024,
            Some("MemAvailable:") => {
                available = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0) / 1024
            }
            _ => {}
        }
    }
    (total, available)
}

#[tauri::command]
pub async fn system_info(wrapper: State<'_, AppStateWrapper>) -> ApiResult<serde_json::Value> {
    let state = wrapper.0.state.read();
    let cache_count = wrapper.0.thumb_cache.len();
    let (total_mb, available_mb) = system_memory_mb();
    Ok(json!({
        "memory": {
            "total_mb": total_mb,
            // used = total - available（MemAvailable 含可回收页缓存，
            // 是"已用"的最接近可读口径；total 为 0 时回落 0）
            "used_mb": total_mb.saturating_sub(available_mb),
            "process_mb": process_mb(),
        },
        "cache": {
            "thumbnail_cache_mb": state.settings.thumbnail_cache_mb,
            "thumbnail_cache_count": cache_count,
            "preview_cache_mb": state.settings.preview_cache_mb,
        },
    }))
}

#[tauri::command]
pub async fn system_diagnostics(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    let state = wrapper.0.state.read();
    let (dag_nodes, dag_edges) = match &state.active_pipeline {
        Some(g) => (g.nodes.len(), g.edges.len()),
        None => (0, 0),
    };
    let loaded_plugins: Vec<String> = wrapper
        .0
        .op_registry
        .list()
        .into_iter()
        .map(|d| d.id)
        .collect();
    let ps = wrapper.0.pipeline_state.read();
    let active_tasks = if ps.state == "running" { 1 } else { 0 };
    Ok(json!({
        "dag_nodes": dag_nodes,
        "dag_edges": dag_edges,
        "loaded_plugins": loaded_plugins,
        "cache_hit_ratio": 0.0,               // 无统计源，如实保持 0
        "active_tasks": active_tasks,
        "recent_logs": wrapper.0.log_buffer.recent(50),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeocodeRequest {
    pub mode: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub address: Option<String>,
}

/// 请求模式：reverse = 坐标 → 地址；forward = 地址 → 坐标。
const MODE_REVERSE: &str = "reverse";
const MODE_FORWARD: &str = "forward";

/// 按 settings 解析地理编码服务商（审计 F09：不再恒 not_implemented）。
/// 依据 `gps_provider` 与 `gps_api_keys`（imgcore-gps providers 的正向
/// geocode 已由 P1-H 修复 status 检查，直接接线）：
/// - provider 未配置 → gps_provider_not_configured
/// - provider 已配置但缺对应 key → gps_api_key_not_configured（明确说明
///   需在设置中配置 key，不再误导）
/// - 两者齐备 → 返回对应 provider 实例
pub fn resolve_provider(
    settings: &imgcore_state::Settings,
) -> Result<Box<dyn imgcore_gps::GeocodeProvider>, ApiError> {
    use imgcore_gps::providers::{baidu::BaiduProvider, gaode::GaodeProvider, google::GoogleProvider};
    use imgcore_state::GpsProvider;

    let key = settings
        .gps_api_keys
        .get(&settings.gps_provider)
        .map(String::as_str)
        .filter(|k| !k.trim().is_empty());
    match (settings.gps_provider, key) {
        (GpsProvider::Gaode, Some(k)) => Ok(Box::new(GaodeProvider::new(k.to_string()))),
        (GpsProvider::Baidu, Some(k)) => Ok(Box::new(BaiduProvider::new(k.to_string()))),
        (GpsProvider::Google, Some(k)) => Ok(Box::new(GoogleProvider::new(k.to_string()))),
        (GpsProvider::None, _) => Err(api_err!(
            "gps_provider_not_configured",
            "no GPS provider configured in settings"
        )),
        (_, None) => Err(api_err!(
            "gps_api_key_not_configured",
            format!(
                "GPS provider {:?} is selected but its API key is missing in settings",
                settings.gps_provider
            )
        )),
    }
}

/// 请求参数校验：reverse 需要 lat/lon，forward 需要非空 address；
/// 未知 mode 明确拒绝（审计 F09 契约：参数错误不再伪装 not_implemented）。
pub fn validate_geocode_request(req: &GeocodeRequest) -> Result<(), ApiError> {
    match req.mode.as_str() {
        MODE_REVERSE => {
            if req.lat.is_none() || req.lon.is_none() {
                Err(api_err!(
                    "invalid_request",
                    "reverse geocode requires lat and lon"
                ))
            } else {
                Ok(())
            }
        }
        MODE_FORWARD => {
            if req.address.as_deref().map(str::trim).unwrap_or("").is_empty() {
                Err(api_err!(
                    "invalid_request",
                    "forward geocode requires a non-empty address"
                ))
            } else {
                Ok(())
            }
        }
        other => Err(api_err!(
            "invalid_request",
            format!(
                "unknown geocode mode '{other}' (expected '{MODE_FORWARD}' or '{MODE_REVERSE}')"
            )
        )),
    }
}

/// imgcore-gps 错误 → ApiResult 错误（统一 geocode_failed 码，附详情）。
fn map_gps_err(e: imgcore_gps::GpsError) -> ApiError {
    api_err!("geocode_failed", e.to_string())
}

#[tauri::command]
pub async fn system_geocode(
    req: GeocodeRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    validate_geocode_request(&req)?;
    let provider = {
        let state = wrapper.0.state.read();
        resolve_provider(&state.settings)?
    };
    match req.mode.as_str() {
        MODE_REVERSE => {
            let addr = provider
                .reverse_geocode(req.lat.unwrap_or(0.0), req.lon.unwrap_or(0.0))
                .await
                .map_err(map_gps_err)?;
            Ok(json!({
                "country": addr.country,
                "province": addr.province,
                "city": addr.city,
                "street": addr.street,
            }))
        }
        MODE_FORWARD => {
            let coord = provider
                .geocode(req.address.as_deref().unwrap_or(""))
                .await
                .map_err(map_gps_err)?;
            Ok(json!({ "lat": coord.lat, "lon": coord.lon }))
        }
        _ => unreachable!("validate_geocode_request 已拦截未知 mode"),
    }
}

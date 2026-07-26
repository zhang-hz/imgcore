use std::time::Instant;
use std::sync::LazyLock;
use serde_json::json;
use serde::Deserialize;
use tauri::State;
use crate::error::ApiResult;
use crate::AppStateWrapper;
use crate::api_err;

static START_TIME: LazyLock<Instant> = LazyLock::new(Instant::now);

fn uptime_secs() -> u64 {
    START_TIME.elapsed().as_secs()
}

#[tauri::command]
pub async fn system_ping() -> ApiResult<serde_json::Value> {
    Ok(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "uptime_sec": uptime_secs(),
    }))
}

#[tauri::command]
pub async fn system_info(wrapper: State<'_, AppStateWrapper>) -> ApiResult<serde_json::Value> {
    let state = wrapper.0.state.read();
    Ok(json!({
        "memory": {
            "total_mb": 0,
            "used_mb": 0,
            "process_mb": 0,
        },
        "cache": {
            "thumbnail_cache_mb": state.settings.thumbnail_cache_mb,
            "thumbnail_cache_count": 0,
            "preview_cache_mb": state.settings.preview_cache_mb.unwrap_or(2048),
        },
    }))
}

#[tauri::command]
pub async fn system_diagnostics(wrapper: State<'_, AppStateWrapper>) -> ApiResult<serde_json::Value> {
    let _state = wrapper.0.state.read();
    Ok(json!({
        "dag_nodes": 0,
        "dag_edges": 0,
        "loaded_plugins": [],
        "cache_hit_ratio": 0.0,
        "active_tasks": 0,
        "recent_logs": [],
    }))
}

#[derive(Deserialize)]
pub struct GeocodeRequest {
    pub mode: String,  // "reverse" or "forward"
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub address: Option<String>,
}

#[tauri::command]
pub async fn system_geocode(
    _req: GeocodeRequest,
) -> ApiResult<serde_json::Value> {
    // Stub - would use imgcore-gps providers
    Err(api_err!("not_implemented", "geocode requires GPS API key configuration"))
}

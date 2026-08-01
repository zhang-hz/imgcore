use crate::api_err;
use crate::error::ApiResult;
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

#[tauri::command]
pub async fn system_info(wrapper: State<'_, AppStateWrapper>) -> ApiResult<serde_json::Value> {
    let state = wrapper.0.state.read();
    let cache_count = wrapper.0.thumb_cache.len();
    Ok(json!({
        "memory": {
            "total_mb": 0,
            "used_mb": 0,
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

#[tauri::command]
pub async fn system_geocode(_req: GeocodeRequest) -> ApiResult<serde_json::Value> {
    Err(api_err!(
        "not_implemented",
        "geocode requires GPS API key configuration"
    ))
}

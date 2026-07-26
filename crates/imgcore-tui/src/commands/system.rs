use std::time::Instant;
use std::sync::OnceLock;
use serde_json::json;
use tauri::State;
use crate::state::AppStateWrapper;
use crate::error::ApiResult;

static START_TIME: OnceLock<Instant> = OnceLock::new();

fn uptime_secs() -> u64 {
    START_TIME.get_or_init(Instant::now).elapsed().as_secs()
}

#[tauri::command]
pub async fn system_ping(wrapper: State<'_, AppStateWrapper>) -> ApiResult<serde_json::Value> {
    Ok(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "uptime_sec": uptime_secs(),
    }))
}

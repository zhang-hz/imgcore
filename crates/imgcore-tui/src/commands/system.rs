use std::time::Instant;
use std::sync::LazyLock;
use serde_json::json;
use crate::error::ApiResult;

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

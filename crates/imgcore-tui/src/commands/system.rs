use crate::error::ApiResult;

#[tauri::command]
pub async fn system_ping() -> ApiResult<serde_json::Value> {
    Ok(serde_json::json!({
        "status": "ok",
        "version": "0.1.0",
        "uptime_sec": 0
    }))
}

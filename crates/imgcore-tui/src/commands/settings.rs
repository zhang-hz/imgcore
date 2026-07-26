use crate::error::ApiResult;

#[tauri::command]
pub async fn settings_get() -> ApiResult<serde_json::Value> {
    Ok(serde_json::json!({"stub": true}))
}

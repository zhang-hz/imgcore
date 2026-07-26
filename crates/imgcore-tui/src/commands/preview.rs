use crate::error::ApiResult;

#[tauri::command]
pub async fn preview_get() -> ApiResult<serde_json::Value> {
    Ok(serde_json::json!({"stub": true}))
}

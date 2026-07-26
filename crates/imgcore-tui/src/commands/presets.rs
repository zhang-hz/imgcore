use crate::error::ApiResult;

#[tauri::command]
pub async fn presets_list() -> ApiResult<serde_json::Value> {
    Ok(serde_json::json!({"stub": true}))
}

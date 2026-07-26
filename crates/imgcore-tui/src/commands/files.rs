use crate::error::ApiResult;

#[tauri::command]
pub async fn files_list() -> ApiResult<serde_json::Value> {
    Ok(serde_json::json!({"stub": true}))
}

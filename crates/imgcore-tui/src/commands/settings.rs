use crate::error::ApiResult;
use crate::AppStateWrapper;
use imgcore_state::Settings;
use tauri::State;

#[tauri::command]
pub async fn settings_get(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Settings> {
    Ok(wrapper.0.state.read().settings.clone())
}

#[tauri::command]
pub async fn settings_set(
    value: Settings,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    wrapper.0.state.write().settings = value;
    Ok(())
}

use crate::api_err;
use crate::error::ApiResult;
use crate::AppStateWrapper;
use imgcore_state::Settings;
use tauri::State;

#[tauri::command]
pub async fn settings_get(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Settings> {
    Ok(wrapper.0.state.read().settings.clone())
}

#[tauri::command]
pub async fn settings_set(value: Settings, wrapper: State<'_, AppStateWrapper>) -> ApiResult<()> {
    {
        let mut state = wrapper.0.state.write();
        state.settings = value;
    }
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(())
}

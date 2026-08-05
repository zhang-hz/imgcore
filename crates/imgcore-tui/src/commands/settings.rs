use crate::api_err;
use crate::error::ApiResult;
use crate::AppStateWrapper;
use imgcore_state::{Settings, SettingsPatch};
use tauri::State;

#[tauri::command]
pub async fn settings_get(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Settings> {
    Ok(wrapper.0.state.read().settings.clone())
}

#[tauri::command]
pub async fn settings_set(
    value: SettingsPatch,
    wrapper: State<'_, AppStateWrapper>,
    app: tauri::AppHandle,
) -> ApiResult<()> {
    {
        let mut state = wrapper.0.state.write();
        // 合并写入（审计 F15）：只覆盖载荷中出现的字段，未出现/为 null 的
        // 字段保留现值——前端保存不再把未管理的 v2 配置/gps_api_keys 等清零。
        state.settings.merge(&value);
    }
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    // 实装 SettingsChanged（审计 F08：变体零发射点）——前端
    // onSettingsChanged → loadSettings 刷新设置面板。
    use tauri::Emitter;
    let _ = app.emit("app_event", crate::events::AppEvent::SettingsChanged);
    Ok(())
}

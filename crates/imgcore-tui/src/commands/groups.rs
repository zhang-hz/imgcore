use crate::api_err;
use crate::error::ApiResult;
use crate::state::AppStateWrapper;
use imgcore_state::FileGroup;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub async fn groups_list(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<FileGroup>> {
    let state = wrapper.0.state.read();
    Ok(state.library.groups().into_iter().cloned().collect())
}

#[tauri::command]
pub async fn groups_create(
    name: String,
    file_ids: Vec<Uuid>,
    color: Option<String>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let mut state = wrapper.0.state.write();
    let group_id = state.library.create_group(&name, &file_ids)
        .map_err(|e| api_err!("create_failed", e.to_string()))?;
    if let Some(c) = color {
        state.library.groups_mut().iter_mut()
            .find(|g| g.id == group_id)
            .map(|g| g.color = Some(c));
    }
    Ok(group_id)
}

#[tauri::command]
pub async fn groups_remove(
    group_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    state.library.delete_group(group_id);
    Ok(())
}

#[tauri::command]
pub async fn groups_rename(
    group_id: Uuid,
    name: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    if let Some(group) = state.library.groups_mut().iter_mut().find(|g| g.id == group_id) {
        group.name = name;
        Ok(())
    } else {
        Err(api_err!("group_not_found", format!("group {} not found", group_id)))
    }
}

#[tauri::command]
pub async fn groups_add_files(
    group_id: Uuid,
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    if let Some(group) = state.library.groups_mut().iter_mut().find(|g| g.id == group_id) {
        for fid in file_ids {
            group.file_ids.insert(fid);
        }
        Ok(())
    } else {
        Err(api_err!("group_not_found", format!("group {} not found", group_id)))
    }
}

#[tauri::command]
pub async fn groups_remove_files(
    group_id: Uuid,
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    if let Some(group) = state.library.groups_mut().iter_mut().find(|g| g.id == group_id) {
        for fid in file_ids {
            group.file_ids.remove(&fid);
        }
        Ok(())
    } else {
        Err(api_err!("group_not_found", format!("group {} not found", group_id)))
    }
}

#[tauri::command]
pub async fn groups_set_color(
    group_id: Uuid,
    color: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    if let Some(group) = state.library.groups_mut().iter_mut().find(|g| g.id == group_id) {
        group.color = Some(color);
        Ok(())
    } else {
        Err(api_err!("group_not_found", format!("group {} not found", group_id)))
    }
}

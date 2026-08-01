use crate::api_err;
use crate::error::ApiResult;
use crate::AppStateWrapper;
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
    let id = {
        let mut state = wrapper.0.state.write();
        state
            .library
            .create_group(&name, &file_ids, color)
            .map_err(|e| api_err!("create_failed", e.to_string()))?
    };
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(id)
}

#[tauri::command]
pub async fn groups_remove(group_id: Uuid, wrapper: State<'_, AppStateWrapper>) -> ApiResult<()> {
    {
        let mut state = wrapper.0.state.write();
        state.library.delete_group(group_id);
    }
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(())
}

#[tauri::command]
pub async fn groups_rename(
    group_id: Uuid,
    name: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let found = {
        let mut state = wrapper.0.state.write();
        if let Some(group) = state
            .library
            .groups_mut()
            .iter_mut()
            .find(|g| g.id == group_id)
        {
            group.name = name;
            true
        } else {
            false
        }
    };
    if found {
        wrapper
            .0
            .save()
            .await
            .map_err(|e| api_err!("save_error", e.to_string()))?;
        Ok(())
    } else {
        Err(api_err!(
            "group_not_found",
            format!("group {} not found", group_id)
        ))
    }
}

#[tauri::command]
pub async fn groups_add_files(
    group_id: Uuid,
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let found = {
        let mut state = wrapper.0.state.write();
        if let Some(group) = state
            .library
            .groups_mut()
            .iter_mut()
            .find(|g| g.id == group_id)
        {
            for fid in file_ids {
                group.file_ids.insert(fid);
            }
            true
        } else {
            false
        }
    };
    if found {
        wrapper
            .0
            .save()
            .await
            .map_err(|e| api_err!("save_error", e.to_string()))?;
        Ok(())
    } else {
        Err(api_err!(
            "group_not_found",
            format!("group {} not found", group_id)
        ))
    }
}

#[tauri::command]
pub async fn groups_remove_files(
    group_id: Uuid,
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let found = {
        let mut state = wrapper.0.state.write();
        if let Some(group) = state
            .library
            .groups_mut()
            .iter_mut()
            .find(|g| g.id == group_id)
        {
            for fid in file_ids {
                group.file_ids.remove(&fid);
            }
            true
        } else {
            false
        }
    };
    if found {
        wrapper
            .0
            .save()
            .await
            .map_err(|e| api_err!("save_error", e.to_string()))?;
        Ok(())
    } else {
        Err(api_err!(
            "group_not_found",
            format!("group {} not found", group_id)
        ))
    }
}

#[tauri::command]
pub async fn groups_set_color(
    group_id: Uuid,
    color: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let found = {
        let mut state = wrapper.0.state.write();
        if let Some(group) = state
            .library
            .groups_mut()
            .iter_mut()
            .find(|g| g.id == group_id)
        {
            group.color = Some(color);
            true
        } else {
            false
        }
    };
    if found {
        wrapper
            .0
            .save()
            .await
            .map_err(|e| api_err!("save_error", e.to_string()))?;
        Ok(())
    } else {
        Err(api_err!(
            "group_not_found",
            format!("group {} not found", group_id)
        ))
    }
}

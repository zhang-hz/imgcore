use crate::api_err;
use crate::error::ApiResult;
use crate::AppStateWrapper;
use imgcore_state::{FileGroup, FileLibrary};
use tauri::State;
use uuid::Uuid;

/// 组名校验（审计 F14）：空串/纯空白拒绝。返回错误消息（None = 合法）。
pub fn group_name_error(name: &str) -> Option<String> {
    if name.trim().is_empty() {
        Some("group name must not be empty".to_string())
    } else {
        None
    }
}

/// file_ids 存在性校验（审计 F14）：返回图库中不存在的 id
/// （空 vec = 全部合法）。命令层校验，避免任意 UUID 被接受并持久化。
pub fn missing_file_ids(library: &FileLibrary, ids: &[Uuid]) -> Vec<Uuid> {
    ids.iter()
        .copied()
        .filter(|id| library.file(*id).is_none())
        .collect()
}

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
    // 审计 F14：创建前校验——name 非空、file_ids 均存在于图库，
    // 不满足时明确报错，不再接受任意 UUID/空串并持久化。
    if let Some(msg) = group_name_error(&name) {
        return Err(api_err!("invalid_name", msg));
    }
    let id = {
        let mut state = wrapper.0.state.write();
        let missing = missing_file_ids(&state.library, &file_ids);
        if !missing.is_empty() {
            return Err(api_err!(
                "file_not_found",
                format!(
                    "file(s) not found in library: {}",
                    missing
                        .iter()
                        .map(|i| i.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            ));
        }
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
    // 审计 F14：加成员前校验 file_ids 均存在于图库（与 groups_create 一致）。
    let missing = {
        let state = wrapper.0.state.read();
        missing_file_ids(&state.library, &file_ids)
    };
    if !missing.is_empty() {
        return Err(api_err!(
            "file_not_found",
            format!(
                "file(s) not found in library: {}",
                missing
                    .iter()
                    .map(|i| i.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        ));
    }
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

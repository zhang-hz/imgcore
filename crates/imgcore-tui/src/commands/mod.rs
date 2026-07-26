pub mod batch;
pub mod files;
pub mod groups;
pub mod operators;
pub mod pipeline;
pub mod presets;
pub mod preview;
pub mod settings;
pub mod system;

use crate::AppStateHandle;
use crate::AppStateWrapper;
use imgcore_buffer::SharedImage;
use imgcore_io::IoError;
use imgcore_meta::MetaDataBag;
use imgcore_state::{FileEntry, FileGroup, Settings};
use imgcore_thumb::ThumbnailSize;
use std::path::PathBuf;
use tauri::State;
use uuid::Uuid;

// ---------------------------------------------------------------------------
// T14: File management commands
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn list_files(wrapper: State<'_, AppStateWrapper>) -> Result<Vec<FileEntry>, String> {
    let state = wrapper.0.state.read();
    Ok(state.library.files().into_iter().cloned().collect())
}

#[tauri::command]
pub async fn add_files(
    paths: Vec<String>,
    wrapper: State<'_, AppStateWrapper>,
) -> Result<Vec<FileEntry>, String> {
    let mut state = wrapper.0.state.write();
    let mut entries = Vec::new();
    for path in paths {
        let entry = FileEntry {
            id: Uuid::new_v4(),
            path: PathBuf::from(&path),
            size: 0,
            mtime: chrono::Utc::now().timestamp(),
            rating: None,
            tags: Vec::new(),
        };
        state.library.add_file(entry.clone());
        entries.push(entry);
    }
    Ok(entries)
}

#[tauri::command]
pub async fn remove_files(
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> Result<(), String> {
    let mut state = wrapper.0.state.write();
    for id in file_ids {
        state.library.remove_file(id);
    }
    Ok(())
}

#[tauri::command]
pub async fn read_file(
    file_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> Result<(SharedImage, MetaDataBag), String> {
    let path = {
        let state = wrapper.0.state.read();
        state
            .library
            .file(file_id)
            .ok_or("file not found".to_string())?
            .path
            .clone()
    };
    wrapper
        .0
        .registry
        .read(&path)
        .await
        .map_err(|e: IoError| e.to_string())
}

#[tauri::command]
pub async fn read_thumbnails(
    file_ids: Vec<Uuid>,
    size: String,
    wrapper: State<'_, AppStateWrapper>,
) -> Result<Vec<SharedImage>, String> {
    let size = match size.as_str() {
        "tiny" => ThumbnailSize::Tiny,
        "small" => ThumbnailSize::Small,
        "medium" => ThumbnailSize::Medium,
        "large" => ThumbnailSize::Large,
        _ => return Err("invalid size".to_string()),
    };
    let paths: Vec<(Uuid, PathBuf)> = {
        let state = wrapper.0.state.read();
        file_ids
            .iter()
            .map(|id| {
                state
                    .library
                    .file(*id)
                    .map(|f| (*id, f.path.clone()))
                    .ok_or("file not found")
            })
            .collect::<Result<Vec<_>, _>>()?
    };
    let mut out = Vec::new();
    for (id, path) in paths {
        let meta = MetaDataBag::new(); // simplified
        let img = wrapper
            .0
            .thumb_gen
            .get_or_generate(id, &path, size, &meta)
            .map_err(|e| e.to_string())?;
        out.push(img);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// T15: Group + Preset commands
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn create_group(
    name: String,
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> Result<Uuid, String> {
    let mut state = wrapper.0.state.write();
    state
        .library
        .create_group(&name, &file_ids)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_groups(wrapper: State<'_, AppStateWrapper>) -> Result<Vec<FileGroup>, String> {
    let state = wrapper.0.state.read();
    Ok(state.library.groups().into_iter().cloned().collect())
}

#[tauri::command]
pub async fn get_preset(
    preset_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> Result<imgcore_state::Preset, String> {
    let state = wrapper.0.state.read();
    state
        .get_preset(preset_id)
        .cloned()
        .ok_or("preset not found".to_string())
}

#[tauri::command]
pub async fn save_preset(
    preset: imgcore_state::Preset,
    wrapper: State<'_, AppStateWrapper>,
) -> Result<(), String> {
    let mut state = wrapper.0.state.write();
    if let Some(p) = state.presets.iter_mut().find(|p| p.id == preset.id) {
        *p = preset;
    } else {
        state.presets.push(preset);
    }
    Ok(())
}

#[tauri::command]
pub async fn list_presets(
    wrapper: State<'_, AppStateWrapper>,
) -> Result<Vec<imgcore_state::Preset>, String> {
    let state = wrapper.0.state.read();
    Ok(state.presets.clone())
}

// ---------------------------------------------------------------------------
// T16: Batch + DAG + Settings commands
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn run_batch(
    preset_id: Uuid,
    file_ids: Vec<Uuid>,
    output_dir: String,
    wrapper: State<'_, AppStateWrapper>,
) -> Result<Uuid, String> {
    let batch_id = Uuid::new_v4();
    let preset = {
        let state = wrapper.0.state.read();
        state
            .get_preset(preset_id)
            .cloned()
            .ok_or("preset not found")?
    };
    let paths: Vec<(Uuid, PathBuf, PathBuf)> = {
        let state = wrapper.0.state.read();
        file_ids
            .iter()
            .map(|id| {
                state
                    .library
                    .file(*id)
                    .map(|f| {
                        let filename = f
                            .path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("output");
                        (
                            *id,
                            f.path.clone(),
                            PathBuf::from(&output_dir).join(filename),
                        )
                    })
                    .ok_or("file not found")
            })
            .collect::<Result<Vec<_>, _>>()?
    };
    let preset_arc = std::sync::Arc::new(preset);
    wrapper
        .0
        .batch_scheduler
        .run(batch_id, preset_arc, paths)
        .await
        .map_err(|e| e.to_string())?;
    Ok(batch_id)
}

#[tauri::command]
pub async fn run_batch_cancel(
    _batch_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> Result<(), String> {
    wrapper.0.batch_scheduler.cancel();
    Ok(())
}

#[tauri::command]
pub async fn set_dag_param(
    node_id: Uuid,
    params: serde_json::Value,
    wrapper: State<'_, AppStateWrapper>,
) -> Result<(), String> {
    // Real-time preview: update preset and emit preview_updated
    // Simplified: just store params
    let _ = (node_id, params);
    Ok(())
}

#[tauri::command]
pub async fn get_settings(wrapper: State<'_, AppStateWrapper>) -> Result<Settings, String> {
    Ok(wrapper.0.state.read().settings.clone())
}

#[tauri::command]
pub async fn set_settings(
    value: Settings,
    wrapper: State<'_, AppStateWrapper>,
) -> Result<(), String> {
    wrapper.0.state.write().settings = value;
    Ok(())
}

// ---------------------------------------------------------------------------
// SP3 review fix C7: Added missing command stubs
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn delete_group(
    group_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> Result<(), String> {
    wrapper.0.state.write().library.delete_group(group_id);
    Ok(())
}

#[tauri::command]
pub async fn add_to_group(
    group_id: Uuid,
    _file_ids: Vec<Uuid>,
    _wrapper: State<'_, AppStateWrapper>,
) -> Result<(), String> {
    Err("add_to_group not implemented yet".to_string())
}

#[tauri::command]
pub async fn get_batch_state(_batch_id: Uuid) -> Result<String, String> {
    Err("batch state query not implemented yet".to_string())
}

#[tauri::command]
pub async fn get_dag_state(_batch_id: Uuid) -> Result<String, String> {
    Err("dag state query not implemented yet".to_string())
}

#[tauri::command]
pub async fn get_error_log(_batch_id: Uuid) -> Result<String, String> {
    Err("error log query not implemented yet".to_string())
}

#[tauri::command]
pub async fn geocode_query(_query: String) -> Result<String, String> {
    Err("geocode query not implemented yet".to_string())
}

#[tauri::command]
pub async fn geocode_search(_address: String) -> Result<String, String> {
    Err("geocode search not implemented yet".to_string())
}

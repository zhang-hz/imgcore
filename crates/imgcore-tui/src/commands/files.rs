use crate::api_err;
use crate::error::ApiResult;
use crate::state::AppStateWrapper;
use imgcore_buffer::SharedImage;
use imgcore_io::IoError;
use imgcore_meta::MetaDataBag;
use imgcore_state::FileEntry;
use imgcore_thumb::ThumbnailSize;
use std::path::PathBuf;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub async fn files_list(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<FileEntry>> {
    let state = wrapper.0.state.read();
    Ok(state.library.files().into_iter().cloned().collect())
}

#[tauri::command]
pub async fn files_add(
    paths: Vec<String>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Vec<FileEntry>> {
    let mut state = wrapper.0.state.write();
    let mut entries = Vec::new();
    for path in paths {
        let entry = FileEntry {
            id: Uuid::new_v4(),
            path: PathBuf::from(&path),
            size: 0,
            mtime: chrono::Utc::now().timestamp(),
        };
        state.library.add_file(entry.clone());
        entries.push(entry);
    }
    Ok(entries)
}

#[tauri::command]
pub async fn files_remove(
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    for id in file_ids {
        state.library.remove_file(id);
    }
    Ok(())
}

#[tauri::command]
pub async fn files_read(
    file_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<(SharedImage, MetaDataBag)> {
    let path = {
        let state = wrapper.0.state.read();
        state
            .library
            .file(file_id)
            .ok_or_else(|| api_err!("file_not_found", format!("file {} not found", file_id)))?
            .path
            .clone()
    };
    wrapper
        .0
        .registry
        .read(&path)
        .await
        .map_err(|e: IoError| e.to_string())
        .map_err(|msg| api_err!("decode_error", msg))
}

#[tauri::command]
pub async fn files_thumbnails(
    file_ids: Vec<Uuid>,
    size: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Vec<SharedImage>> {
    let thumb_size = match size.as_str() {
        "tiny" => ThumbnailSize::Tiny,
        "small" => ThumbnailSize::Small,
        "medium" => ThumbnailSize::Medium,
        "large" => ThumbnailSize::Large,
        _ => return Err(api_err!("invalid_param", "invalid thumbnail size")),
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
                    .ok_or_else(|| api_err!("file_not_found", format!("file {} not found", id)))
            })
            .collect::<ApiResult<Vec<_>>>()?
    };
    let mut out = Vec::new();
    for (id, path) in paths {
        let meta = MetaDataBag::new();
        let img = wrapper
            .0
            .thumb_gen
            .get_or_generate(id, &path, thumb_size, &meta)
            .map_err(|e| api_err!("generate_error", e.to_string()))?;
        out.push(img);
    }
    Ok(out)
}

use crate::api_err;
use crate::error::ApiResult;
use crate::AppStateWrapper;
use imgcore_buffer::SharedImage;
use imgcore_io::IoError;
use imgcore_meta::MetaDataBag;
use imgcore_state::FileEntry;
use imgcore_thumb::ThumbnailSize;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use tauri::State;
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

/// 单个路径加入图库（files_add 与 files_open_dialog 复用）。
/// 只更新内存状态；持久化由调用方统一 `save()` 一次。
fn add_path_to_library(wrapper: &AppStateWrapper, path: &Path) -> FileEntry {
    let mut state = wrapper.0.state.write();
    let entry = FileEntry {
        id: Uuid::new_v4(),
        path: path.to_path_buf(),
        size: 0,
        mtime: chrono::Utc::now().timestamp(),
        rating: None,
        color_label: None,
        tags: Vec::new(),
    };
    state.library.add_file(entry.clone());
    entry
}

#[tauri::command]
pub async fn files_list(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<FileEntry>> {
    let state = wrapper.0.state.read();
    Ok(state.library.files().into_iter().cloned().collect())
}

/// 设置前端当前活动文件（写入 AppState.active_file_id；pipeline_execute 的
/// no_active_file 错误路径来源）。`file_id = None` 清除选择。
#[tauri::command]
pub async fn files_select(
    file_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    // 竞态修复（B2）：校验与写入必须在同一把写锁内完成 —— 原实现分两次
    // 获取锁（先 read 校验、再 write 写入），并发 files_remove 可插入其间把
    // 文件删掉，导致 active_file_id 指向已删除文件并持久化。
    {
        let mut state = wrapper.0.state.write();
        if let Some(id) = file_id {
            if state.library.file(id).is_none() {
                return Err(api_err!("file_not_found", format!("file {} not found", id)));
            }
        }
        state.active_file_id = file_id;
    }
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(())
}

#[tauri::command]
pub async fn files_add(
    paths: Vec<String>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Vec<FileEntry>> {
    let entries: Vec<FileEntry> = paths
        .iter()
        .map(|p| add_path_to_library(&wrapper, Path::new(p)))
        .collect();
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(entries)
}

#[tauri::command]
pub async fn files_remove(
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    {
        let mut state = wrapper.0.state.write();
        for id in file_ids {
            state.library.remove_file(id);
        }
    }
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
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

#[derive(Serialize)]
pub struct FileMetadataResponse {
    pub file_id: Uuid,
    pub path: String,
    pub size: u64,
    pub mtime: i64,
    pub image_info: Option<ImageInfoResponse>,
    pub exif: ExifSummary,
    pub rating: Option<i8>,
    pub color_label: Option<String>,
    pub tags: Vec<String>,
    pub gps: Option<GpsCoordResponse>,
}

#[derive(Serialize)]
pub struct ImageInfoResponse {
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub bit_depth: u8,
    pub color_space: String,
}

#[derive(Serialize)]
pub struct ExifSummary {
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub lens: Option<String>,
    pub focal_length: Option<String>,
    pub aperture: Option<String>,
    pub shutter_speed: Option<String>,
    pub iso: Option<u32>,
    pub date_taken: Option<i64>,
}

#[derive(Serialize)]
pub struct GpsCoordResponse {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: Option<f64>,
}

#[tauri::command]
pub async fn files_metadata(
    file_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<FileMetadataResponse> {
    let state = wrapper.0.state.read();
    let file = state
        .library
        .file(file_id)
        .ok_or_else(|| api_err!("file_not_found", format!("file {} not found", file_id)))?;

    Ok(FileMetadataResponse {
        file_id,
        path: file.path.display().to_string(),
        size: file.size,
        mtime: file.mtime,
        image_info: None,
        exif: ExifSummary {
            camera_make: None,
            camera_model: None,
            lens: None,
            focal_length: None,
            aperture: None,
            shutter_speed: None,
            iso: None,
            date_taken: None,
        },
        rating: file.rating,
        color_label: file.color_label.clone(),
        tags: file.tags.clone(),
        gps: None,
    })
}

#[derive(Serialize)]
pub struct HistogramResponse {
    pub r: Vec<u32>,
    pub g: Vec<u32>,
    pub b: Vec<u32>,
    pub luminance: Vec<u32>,
    pub bins: u32,
}

#[tauri::command]
pub async fn files_histogram(
    file_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<HistogramResponse> {
    let _path = {
        let state = wrapper.0.state.read();
        state
            .library
            .file(file_id)
            .ok_or_else(|| api_err!("file_not_found", format!("file {} not found", file_id)))?
            .path
            .clone()
    };
    Ok(HistogramResponse {
        r: vec![0u32; 256],
        g: vec![0u32; 256],
        b: vec![0u32; 256],
        luminance: vec![0u32; 256],
        bins: 256,
    })
}

#[tauri::command]
pub async fn files_set_rating(
    file_id: Uuid,
    rating: Option<i8>,
    color_label: Option<String>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    if let Some(r) = rating {
        if !(1..=5).contains(&r) {
            return Err(api_err!("invalid_rating", "rating must be 1-5"));
        }
    }
    let found = {
        let mut state = wrapper.0.state.write();
        if let Some(file) = state.library.file_mut(file_id) {
            file.rating = rating;
            file.color_label = color_label;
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
            "file_not_found",
            format!("file {} not found", file_id)
        ))
    }
}

#[tauri::command]
pub async fn files_set_tags(
    file_id: Uuid,
    tags: Vec<String>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let found = {
        let mut state = wrapper.0.state.write();
        if let Some(file) = state.library.file_mut(file_id) {
            file.tags = tags;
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
            "file_not_found",
            format!("file {} not found", file_id)
        ))
    }
}

#[derive(Deserialize)]
pub struct FileFilterDef {
    pub name: String,
    pub extensions: Vec<String>,
}

#[tauri::command]
pub async fn files_open_dialog(
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Vec<Uuid>> {
    let picked = app
        .dialog()
        .file()
        .add_filter(
            "Images",
            &[
                "png", "jpg", "jpeg", "tiff", "webp", "raw", "arw", "cr2", "dng", "jxl", "avif",
                "heif",
            ],
        )
        .blocking_pick_files();
    let Some(files) = picked else {
        return Ok(vec![]); // 用户取消 → 空列表（非错误）
    };
    let mut added = Vec::new();
    for path in files {
        let p = path
            .into_path()
            .map_err(|e| api_err!("internal_error", format!("dialog path: {e}")))?;
        added.push(add_path_to_library(&wrapper, &p).id);
    }
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    tracing::info!(
        code = "dialog_opened",
        file_count = added.len(),
        "file dialog opened"
    );
    Ok(added)
}

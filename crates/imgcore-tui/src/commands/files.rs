use crate::api_err;
use crate::error::ApiResult;
use crate::state::AppStateWrapper;
use imgcore_buffer::SharedImage;
use imgcore_io::IoError;
use imgcore_meta::MetaDataBag;
use imgcore_state::FileEntry;
use imgcore_thumb::ThumbnailSize;
use serde::{Deserialize, Serialize};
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
            rating: None,
            tags: Vec::new(),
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

// ---- Task 2.3: files.metadata ----

#[derive(Serialize)]
pub struct FileMetadataResponse {
    pub file_id: Uuid,
    pub path: String,
    pub size: u64,
    pub mtime: i64,
    pub image_info: Option<ImageInfoResponse>,
    pub exif: ExifSummary,
    pub rating: Option<i8>,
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
    let file = state.library.file(file_id)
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
        tags: file.tags.clone(),
        gps: None,
    })
}

// ---- Task 2.4: files.histogram ----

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
    // Verify file exists
    let _path = {
        let state = wrapper.0.state.read();
        state.library.file(file_id)
            .ok_or_else(|| api_err!("file_not_found", format!("file {} not found", file_id)))?
            .path.clone()
    };
    // Placeholder: return empty histogram (bins=256, all zeros)
    Ok(HistogramResponse {
        r: vec![0u32; 256],
        g: vec![0u32; 256],
        b: vec![0u32; 256],
        luminance: vec![0u32; 256],
        bins: 256,
    })
}

// ---- Task 2.5: files.set_rating ----

#[derive(Deserialize)]
pub struct SetRatingRequest {
    pub file_id: Uuid,
    pub rating: Option<i8>,
    pub color_label: Option<String>,
}

#[tauri::command]
pub async fn files_set_rating(
    req: SetRatingRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    if let Some(r) = req.rating {
        if !(1..=5).contains(&r) {
            return Err(api_err!("invalid_rating", "rating must be 1-5"));
        }
    }
    let mut state = wrapper.0.state.write();
    if let Some(file) = state.library.file_mut(req.file_id) {
        file.rating = req.rating;
        Ok(())
    } else {
        Err(api_err!("file_not_found", format!("file {} not found", req.file_id)))
    }
}

// ---- Task 2.5: files.set_tags ----

#[derive(Deserialize)]
pub struct SetTagsRequest {
    pub file_id: Uuid,
    pub tags: Vec<String>,
}

#[tauri::command]
pub async fn files_set_tags(
    req: SetTagsRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    if let Some(file) = state.library.file_mut(req.file_id) {
        file.tags = req.tags;
        Ok(())
    } else {
        Err(api_err!("file_not_found", format!("file {} not found", req.file_id)))
    }
}

// ---- Task 2.6: files.open_dialog ----

#[derive(Deserialize)]
pub struct OpenDialogRequest {
    pub multiple: bool,
    pub filters: Option<Vec<FileFilterDef>>,
}

#[derive(Deserialize)]
pub struct FileFilterDef {
    pub name: String,
    pub extensions: Vec<String>,
}

#[tauri::command]
pub async fn files_open_dialog(
    _req: OpenDialogRequest,
) -> ApiResult<Vec<String>> {
    Err(api_err!("not_implemented", "files.open_dialog requires tauri-plugin-dialog integration"))
}

use crate::api_err;
use crate::error::ApiResult;
use crate::{AppStateHandle, AppStateWrapper};
use imgcore_buffer::SharedImage;
use imgcore_io::IoError;
use imgcore_meta::MetaDataBag;
use imgcore_state::FileEntry;
use imgcore_thumb::ThumbnailSize;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::Manager;
use tauri::State;
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

/// 校验路径存在并规范化（canonicalize），返回规范化路径与真实元数据。
/// 文件不存在或不可访问返回明确错误——避免制造 size=0/mtime=now 的幻影条目。
pub fn prepare_path(path: &Path) -> ApiResult<(PathBuf, std::fs::Metadata)> {
    let meta = std::fs::metadata(path)
        .map_err(|e| api_err!("file_not_found", format!("{}: {e}", path.display())))?;
    if !meta.is_file() {
        return Err(api_err!(
            "file_not_found",
            format!("{}: not a file", path.display())
        ));
    }
    let canon = path
        .canonicalize()
        .map_err(|e| api_err!("file_not_found", format!("{}: {e}", path.display())))?;
    Ok((canon, meta))
}

fn system_time_ts(t: Option<std::time::SystemTime>) -> i64 {
    t.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or_else(|| chrono::Utc::now().timestamp())
}

/// 将规范化路径写入图库（幂等去重：canonical 路径已存在时返回既有条目，
/// 不产生重复条目）。size/mtime 来自 fs::metadata 真实值。
/// 只更新内存状态；持久化由调用方统一 `save()` 一次。
pub fn insert_prepared_path(
    wrapper: &AppStateWrapper,
    canon: PathBuf,
    meta: std::fs::Metadata,
) -> FileEntry {
    let mut state = wrapper.0.state.write();
    if let Some(existing) = state.library.find_by_path(&canon) {
        return existing.clone();
    }
    let entry = FileEntry {
        id: Uuid::new_v4(),
        path: canon,
        size: meta.len(),
        mtime: system_time_ts(meta.modified().ok()),
        rating: None,
        color_label: None,
        tags: Vec::new(),
    };
    state.library.add_file(entry.clone());
    entry
}

/// 单个路径加入图库（files_add 与 files_open_dialog 复用）：
/// 存在性校验 + canonicalize + canonical 路径去重（幂等）；size/mtime 取
/// fs::metadata 真实值。只更新内存状态；持久化由调用方统一 `save()` 一次。
pub fn add_path_to_library(wrapper: &AppStateWrapper, path: &Path) -> ApiResult<FileEntry> {
    let (canon, meta) = prepare_path(path)?;
    Ok(insert_prepared_path(wrapper, canon, meta))
}

/// 批量添加路径（files_add 核心逻辑，与 tauri::State 解耦便于测试）：
/// 先全部校验/规范化，任一路径无效则整体报错（不产生部分写入）；
/// 再一次性写入；同路径重复添加返回既有条目（幂等）。
pub fn add_paths_to_library(
    wrapper: &AppStateWrapper,
    paths: &[String],
) -> ApiResult<Vec<FileEntry>> {
    let mut prepared = Vec::with_capacity(paths.len());
    for p in paths {
        prepared.push(prepare_path(Path::new(p))?);
    }
    let mut entries = Vec::with_capacity(prepared.len());
    for (canon, meta) in prepared {
        entries.push(insert_prepared_path(wrapper, canon, meta));
    }
    Ok(entries)
}

#[tauri::command]
pub async fn files_list(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<FileEntry>> {
    let state = wrapper.0.state.read();
    Ok(state.library.files().into_iter().cloned().collect())
}

/// 设置前端当前活动文件（写入 AppState.active_file_id；pipeline_execute 的
/// no_active_file 错误路径来源）。`file_id = None` 清除选择。
/// 返回 true 表示 active_file_id 实际变化（调用方据此决定是否落盘）。
pub fn select_file(wrapper: &AppStateWrapper, file_id: Option<Uuid>) -> ApiResult<bool> {
    // 竞态修复（B2）：校验与写入必须在同一把写锁内完成 —— 原实现分两次
    // 获取锁（先 read 校验、再 write 写入），并发 files_remove 可插入其间把
    // 文件删掉，导致 active_file_id 指向已删除文件并持久化。
    let changed = {
        let mut state = wrapper.0.state.write();
        if let Some(id) = file_id {
            if state.library.file(id).is_none() {
                return Err(api_err!("file_not_found", format!("file {} not found", id)));
            }
        }
        let changed = state.active_file_id != file_id;
        state.active_file_id = file_id;
        changed
    };
    Ok(changed)
}

#[tauri::command]
pub async fn files_select(
    file_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    // F14：仅 active_file_id 实际变化时才 save——不再每次点选都全量写盘 state JSON。
    // （重复选中同一文件不产生任何落盘 I/O。）
    let changed = select_file(&wrapper, file_id)?;
    if changed {
        wrapper
            .0
            .save()
            .await
            .map_err(|e| api_err!("save_error", e.to_string()))?;
    }
    Ok(())
}

#[tauri::command]
pub async fn files_add(
    paths: Vec<String>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Vec<FileEntry>> {
    // F14：存在性校验 + canonicalize + canonical 路径去重；size/mtime 取真实值。
    let entries = add_paths_to_library(&wrapper, &paths)?;
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(entries)
}

/// 批量删除文件（files_remove 核心逻辑，与 tauri::State 解耦便于测试）。
/// F14：删除时若 id 等于 state.active_file_id 则一并置 None，
/// 避免持久化悬垂引用（active_file_id 指向已删除文件）。
pub fn remove_files(wrapper: &AppStateWrapper, file_ids: &[Uuid]) -> ApiResult<()> {
    {
        let mut state = wrapper.0.state.write();
        for id in file_ids {
            state.library.remove_file(*id);
            // 一并失效缩略图内存缓存，避免已删除文件占缓存预算
            wrapper.0.thumb_cache.invalidate(*id);
            if state.active_file_id == Some(*id) {
                state.active_file_id = None;
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn files_remove(
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    remove_files(&wrapper, &file_ids)?;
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

/// files_thumbnails 单条结果（审计 F05/F06 契约形状）：`file_id` + 可直接
/// 交前端 `convertFileSrc` 的缩略图绝对路径。单文件失败时 `path` 为 None、
/// `error` 携带原因（审计 F14——一格坏图不再拖垮整批）。
#[derive(Serialize)]
pub struct ThumbnailResponse {
    pub file_id: Uuid,
    /// 落盘缩略图 JPEG 的绝对路径（成功时）；失败时为 None
    pub path: Option<String>,
    /// 失败原因（成功时为 None）
    pub error: Option<String>,
}

/// files_thumbnails 核心逻辑（与 tauri::State 解耦便于测试）：
/// - 逐文件错误隔离：任一条失败只标记该条，其余正常返回（审计 F14）
/// - 解码/编码/落盘整体放入 spawn_blocking，不占 async 运行时线程（F24）
/// - 读取真实 EXIF 方向传入生成链（审计 F21——竖拍缩略图不再横置）
pub async fn thumbnails_for_ids(
    handle: &AppStateHandle,
    file_ids: &[Uuid],
    thumb_size: ThumbnailSize,
    out_dir: PathBuf,
) -> Vec<ThumbnailResponse> {
    // 图库查不到的条目直接记为失败（不再整体报错，保持与请求 1:1 对齐）
    let jobs: Vec<(Uuid, Option<PathBuf>)> = {
        let state = handle.state.read();
        file_ids
            .iter()
            .map(|id| (*id, state.library.file(*id).map(|f| f.path.clone())))
            .collect()
    };
    let thumb_gen = handle.thumb_gen.clone();
    tokio::task::spawn_blocking(move || {
        let mut out = Vec::with_capacity(jobs.len());
        for (id, path) in jobs {
            let Some(path) = path else {
                out.push(ThumbnailResponse {
                    file_id: id,
                    path: None,
                    error: Some("file_not_found: no such file in library".to_string()),
                });
                continue;
            };
            // 读取真实 EXIF 方向（无 EXIF/解析失败按 Identity）
            let mut meta = MetaDataBag::new();
            meta.orientation = imgcore_io::metadata::exif::read_orientation(&path)
                .unwrap_or(imgcore_buffer::Orientation::Identity);
            match thumb_gen.get_or_generate_file(id, &path, thumb_size, &meta, &out_dir) {
                Ok(p) => out.push(ThumbnailResponse {
                    file_id: id,
                    path: Some(p.display().to_string()),
                    error: None,
                }),
                Err(e) => {
                    tracing::warn!(file_id = %id, error = %e, "thumbnail generation failed");
                    out.push(ThumbnailResponse {
                        file_id: id,
                        path: None,
                        error: Some(e.to_string()),
                    });
                }
            }
        }
        out
    })
    .await
    .unwrap_or_else(|e| {
        // spawn_blocking 任务本身 panic/取消：逐条标记失败（不整体报错）
        file_ids
            .iter()
            .map(|id| ThumbnailResponse {
                file_id: *id,
                path: None,
                error: Some(format!("blocking task failed: {e}")),
            })
            .collect()
    })
}

#[tauri::command]
pub async fn files_thumbnails(
    file_ids: Vec<Uuid>,
    size: String,
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Vec<ThumbnailResponse>> {
    let thumb_size = match size.as_str() {
        "tiny" => ThumbnailSize::Tiny,
        "small" => ThumbnailSize::Small,
        "medium" => ThumbnailSize::Medium,
        "large" => ThumbnailSize::Large,
        _ => return Err(api_err!("invalid_param", "invalid thumbnail size")),
    };
    // 缩略图缓存目录放在 app_data_dir（asset 协议作用域 $APPDATA/** 内，
    // 前端 convertFileSrc 才能加载返回的绝对路径）
    let cache_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| api_err!("internal_error", format!("app data dir: {e}")))?
        .join("thumb_cache");
    Ok(thumbnails_for_ids(&wrapper.0, &file_ids, thumb_size, cache_dir).await)
}

#[derive(Debug, Serialize)]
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

#[derive(Debug, Serialize)]
pub struct ImageInfoResponse {
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub bit_depth: u8,
    pub color_space: String,
}

#[derive(Debug, Serialize)]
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

#[derive(Debug, Serialize)]
pub struct GpsCoordResponse {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: Option<f64>,
}

/// files_metadata 核心逻辑（与 tauri::State 解耦便于测试，审计 F14/F33）：
/// 读取真实文件元数据——fs::metadata 的 size/mtime、EXIF 摘要、GPS、
/// 图片尺寸/位深（仅解码头信息，不读全图）。文件不存在返回明确错误。
/// EXIF/GPS/图片头读取为文件 I/O，放入 spawn_blocking 不占 async 线程。
pub async fn metadata_for_id(
    wrapper: &AppStateWrapper,
    file_id: Uuid,
) -> ApiResult<FileMetadataResponse> {
    let (path, rating, color_label, tags) = {
        let state = wrapper.0.state.read();
        let file = state
            .library
            .file(file_id)
            .ok_or_else(|| api_err!("file_not_found", format!("file {} not found", file_id)))?;
        (
            file.path.clone(),
            file.rating,
            file.color_label.clone(),
            file.tags.clone(),
        )
    };
    // path 需要在闭包内读取、闭包外展示——先克隆一份进闭包
    let path_for_task = path.clone();
    let (fs_meta, exif, gps, image_info) = tokio::task::spawn_blocking(move || {
        // 实时读 fs::metadata——导入后文件可能被外部修改/删除
        let fs_meta = std::fs::metadata(&path_for_task).map_err(|e| {
            api_err!(
                "file_not_found",
                format!("{}: {e}", path_for_task.display())
            )
        })?;
        let exif =
            imgcore_io::metadata::exif::read_exif_summary(&path_for_task).unwrap_or_default();
        let gps = imgcore_io::metadata::exif::read_gps(&path_for_task);
        let image_info = imgcore_io::metadata::exif::read_image_info(&path_for_task).map(|i| {
            ImageInfoResponse {
                width: i.width,
                height: i.height,
                format: i.format,
                bit_depth: i.bit_depth,
                color_space: i.color_space,
            }
        });
        Ok::<_, crate::error::ApiError>((fs_meta, exif, gps, image_info))
    })
    .await
    .map_err(|e| api_err!("internal_error", format!("metadata task: {e}")))??;

    Ok(FileMetadataResponse {
        file_id,
        path: path.display().to_string(),
        size: fs_meta.len(),
        mtime: system_time_ts(fs_meta.modified().ok()),
        image_info,
        exif: ExifSummary {
            camera_make: exif.camera_make,
            camera_model: exif.camera_model,
            lens: exif.lens,
            focal_length: exif.focal_length,
            aperture: exif.aperture,
            shutter_speed: exif.shutter_speed,
            iso: exif.iso,
            date_taken: exif.date_taken,
        },
        rating,
        color_label,
        tags,
        gps: gps.map(|g| GpsCoordResponse {
            latitude: g.latitude,
            longitude: g.longitude,
            altitude: g.altitude,
        }),
    })
}

#[tauri::command]
pub async fn files_metadata(
    file_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<FileMetadataResponse> {
    metadata_for_id(&wrapper, file_id).await
}

#[derive(Debug, Serialize)]
pub struct HistogramResponse {
    pub r: Vec<u32>,
    pub g: Vec<u32>,
    pub b: Vec<u32>,
    pub luminance: Vec<u32>,
    pub bins: u32,
}

/// 直方图核心计算（与 tauri::State 解耦便于测试，审计 F06/F09/F27）：
/// 解码图像（image crate，与 P1-A 缩略图解码路径一致——调用方应置于
/// spawn_blocking 中，审计 F24）后按 r/g/b/luminance 各统计 `bins` 个桶。
/// luminance 用 Rec.709 加权（0.2126R + 0.7152G + 0.0722B）。
/// 解码失败（文件损坏/格式不支持）返回明确错误。
pub fn compute_histogram(
    path: &Path,
    bins: u32,
) -> ApiResult<(Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>)> {
    // 防御：bins=0 时 (bins-1) 下溢 panic；命令层已校验 [16,1024]，纯函数
    // 直接调用也保持安全
    if bins < 2 {
        return Err(api_err!(
            "invalid_param",
            format!("bins must be >= 2, got {bins}")
        ));
    }
    // 文件不存在 → file_not_found（区别于损坏文件的 decode_error）
    if !path.exists() {
        return Err(api_err!(
            "file_not_found",
            format!("{}: no such file", path.display())
        ));
    }
    let reader = image::ImageReader::open(path)
        .map_err(|e| api_err!("decode_error", format!("{}: {e}", path.display())))?;
    // 优先按内容嗅探格式（比 image::open 的扩展名猜测更稳），嗅探失败回退
    let img = match reader.with_guessed_format() {
        Ok(r) => r.decode(),
        Err(_) => image::open(path),
    }
    .map_err(|e| api_err!("decode_error", format!("{}: {e}", path.display())))?;
    let rgb = img.to_rgb8();
    let mut r = vec![0u32; bins as usize];
    let mut g = vec![0u32; bins as usize];
    let mut b = vec![0u32; bins as usize];
    let mut luminance = vec![0u32; bins as usize];
    // 值 v(0..=255) → 桶 (v * (bins-1)) / 255（整数精确映射，无浮点误差）
    let last = bins - 1;
    for p in rgb.pixels() {
        let (pr, pg, pb) = (p[0] as u32, p[1] as u32, p[2] as u32);
        r[((pr * last) / 255) as usize] += 1;
        g[((pg * last) / 255) as usize] += 1;
        b[((pb * last) / 255) as usize] += 1;
        // Rec.709 加权亮度（2126/7152/722 为 0.2126/0.7152/0.0722 的 1e4 倍）
        let luma = (2126 * pr + 7152 * pg + 722 * pb) / 10000;
        luminance[((luma * last) / 255) as usize] += 1;
    }
    Ok((r, g, b, luminance))
}

/// files_histogram 核心逻辑（与 tauri::State 解耦便于测试）。
/// `bins` 合法范围 [16, 1024]，非法值拒绝（前后端契约，审计 F06/F27）。
/// 解码 + 统计整体放入 spawn_blocking，不占 async 运行时线程。
pub async fn histogram_for_id(
    wrapper: &AppStateWrapper,
    file_id: Uuid,
    bins: u32,
) -> ApiResult<HistogramResponse> {
    if !(16..=1024).contains(&bins) {
        return Err(api_err!(
            "invalid_param",
            format!("bins must be in [16, 1024], got {bins}")
        ));
    }
    let path = {
        let state = wrapper.0.state.read();
        state
            .library
            .file(file_id)
            .ok_or_else(|| api_err!("file_not_found", format!("file {} not found", file_id)))?
            .path
            .clone()
    };
    let (r, g, b, luminance) = tokio::task::spawn_blocking(move || compute_histogram(&path, bins))
        .await
        .map_err(|e| api_err!("internal_error", format!("histogram task: {e}")))??;
    Ok(HistogramResponse {
        r,
        g,
        b,
        luminance,
        bins,
    })
}

#[tauri::command]
pub async fn files_histogram(
    file_id: Uuid,
    bins: Option<u32>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<HistogramResponse> {
    histogram_for_id(&wrapper, file_id, bins.unwrap_or(256)).await
}

/// 评星/色标部分更新核心（audit 2026-08-03 high#1 契约修复）：
/// rating: None=不动；Some(0)=清除评分；Some(1..=5)=设置。
/// color_label: 外层 None=不动；Some(None)=清除色标；Some(Some(c))=设置。
/// 先校验后提交——任一校验失败返回 Err 且不修改任何字段。
pub(crate) fn apply_rating(
    file: &mut imgcore_state::library::FileEntry,
    rating: Option<i8>,
    color_label: Option<Option<String>>,
) -> Result<(), String> {
    if let Some(r) = rating {
        if !(0..=5).contains(&r) {
            return Err(format!("rating must be 0-5, got {r}"));
        }
    }
    if let Some(r) = rating {
        file.rating = if r == 0 { None } else { Some(r) };
    }
    if let Some(cl) = color_label {
        file.color_label = cl;
    }
    Ok(())
}

#[tauri::command]
pub async fn files_set_rating(
    file_id: Uuid,
    rating: Option<i8>,
    color_label: Option<Option<String>>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let found = {
        let mut state = wrapper.0.state.write();
        if let Some(file) = state.library.file_mut(file_id) {
            apply_rating(file, rating, color_label)
                .map_err(|m| api_err!("invalid_rating", m))?;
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

/// 打开文件选择对话框并把所选文件加入图库，返回新增条目 id 列表（Vec<Uuid>，
/// 非路径——前端不得把返回值当路径再调 files_add）。用户取消返回空列表（非错误）。
/// `multiple` 为 false 时单选，None/true 默认多选（与前端 filesApi.openDialog(multiple)
/// 参数契约一致）。阻塞对话框调用放入 spawn_blocking，不占 async 运行时线程（F14）。
#[tauri::command]
pub async fn files_open_dialog(
    multiple: Option<bool>,
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Vec<Uuid>> {
    let multi = multiple.unwrap_or(true);
    let picked = tokio::task::spawn_blocking(move || {
        let dialog = app.dialog().file().add_filter(
            "Images",
            &[
                "png", "jpg", "jpeg", "tiff", "webp", "raw", "arw", "cr2", "dng", "jxl", "avif",
                "heif",
            ],
        );
        if multi {
            dialog.blocking_pick_files()
        } else {
            dialog.blocking_pick_file().map(|p| vec![p])
        }
    })
    .await
    .map_err(|e| api_err!("internal_error", format!("dialog task: {e}")))?;
    let Some(files) = picked else {
        return Ok(vec![]); // 用户取消 → 空列表（非错误）
    };
    let mut added = Vec::new();
    for path in files {
        let p = path
            .into_path()
            .map_err(|e| api_err!("internal_error", format!("dialog path: {e}")))?;
        added.push(add_path_to_library(&wrapper, &p)?.id);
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

#[cfg(test)]
mod tests {
    use super::apply_rating;
    use imgcore_state::library::FileEntry;
    use std::path::PathBuf;
    use uuid::Uuid;

    fn entry() -> FileEntry {
        FileEntry {
            id: Uuid::new_v4(),
            path: PathBuf::from("/tmp/f.jpg"),
            size: 1,
            mtime: 0,
            rating: Some(3),
            color_label: Some("red".into()),
            tags: vec![],
        }
    }

    #[test]
    fn apply_rating_sets_rating_and_color() {
        let mut e = entry();
        apply_rating(&mut e, Some(4), Some(Some("blue".into()))).unwrap();
        assert_eq!(e.rating, Some(4));
        assert_eq!(e.color_label, Some("blue".into()));
    }

    #[test]
    fn apply_rating_zero_clears_rating_only() {
        let mut e = entry();
        apply_rating(&mut e, Some(0), None).unwrap();
        assert_eq!(e.rating, None);
        assert_eq!(e.color_label, Some("red".into()), "未传色标不得改动");
    }

    #[test]
    fn apply_rating_color_only_keeps_rating() {
        let mut e = entry();
        apply_rating(&mut e, None, Some(Some("green".into()))).unwrap();
        assert_eq!(e.rating, Some(3), "未传 rating 不得改动");
        assert_eq!(e.color_label, Some("green".into()));
    }

    #[test]
    fn apply_rating_explicit_null_clears_color() {
        let mut e = entry();
        apply_rating(&mut e, None, Some(None)).unwrap();
        assert_eq!(e.rating, Some(3));
        assert_eq!(e.color_label, None);
    }

    #[test]
    fn apply_rating_rejects_out_of_range_without_mutation() {
        let mut e = entry();
        let err = apply_rating(&mut e, Some(6), None).unwrap_err();
        assert!(err.contains("0-5"), "err: {err}");
        assert_eq!(e.rating, Some(3), "校验失败不得修改任何字段");
        assert_eq!(e.color_label, Some("red".into()));
    }
}

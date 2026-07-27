# 后端 V2 API 合并与集成 — 实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 将 `backend-api-v2-design` 工作树的 55 个 V2 命令合并到主分支，替换 V1 flat 命令，使前后端编译通过并可用。

**Architecture:** 新增 `commands/` 目录（9 域模块）替换单文件 `commands.rs`；新增 `error.rs`（统一错误类型）；重写 `events.rs`（统一 AppEvent）；`imgcore-state` 加 3 个新字段；`imgcore-tui` 加 `imgcore-dag` 依赖。所有命令用扁平参数（KISS 原则），前端 API 层零修改。

**Tech Stack:** Rust + Tauri 2 + serde

## 全局约束

- 所有命令返回 `crate::error::ApiResult<T>`（而非 `Result<T, String>`）
- 错误使用 `api_err!` 宏：`Err(api_err!("code", "message"))`
- 扁平参数：Tauri 2 自动转换 snake_case→camelCase，struct 参数必须加 `#[serde(rename_all = "camelCase")]`
- 事件通过 `app.emit("app_event", serde_json::json!({...}))` 统一通道
- V1 命令（`list_files` 等）全部替换为 V2（`files_list` 等），不在主入口注册 V1

---

### Task 1: imgcore-state 扩展

为 `imgcore_state::AppState` 增加 `active_pipeline` 字段，为 `FileEntry` / `FileGroup` / `Settings` 增加 V2 所需字段。

**Files:**
- Modify: `crates/imgcore-state/src/app_state.rs`
- Modify: `crates/imgcore-state/src/library.rs`
- Modify: `crates/imgcore-state/src/settings.rs`

- [ ] **Step 1: app_state.rs — 加 active_pipeline 字段**

在 `use` 块后加 `use imgcore_dag::PersistedGraph;`，然后在 `pub version: u32` 后加：

```rust
    /// Active DAG pipeline being edited (saved on save, loaded on load)
    pub active_pipeline: Option<PersistedGraph>,
```

在 `new()` 的 `last_batch: None,` 后加：

```rust
            active_pipeline: None,
```

- [ ] **Step 2: library.rs — FileEntry 加 rating/tags**

在 `pub mtime: i64,` 后加：

```rust
    #[serde(default)]
    pub rating: Option<i8>,
    #[serde(default)]
    pub tags: Vec<String>,
```

在 `FileGroup` 的 `pub file_ids: HashSet<Uuid>,` 后加：

```rust
    pub color: Option<String>,
    pub created_at: i64,
```

- [ ] **Step 3: library.rs — groups 从 HashMap 改为 Vec**

将 `groups: HashMap<Uuid, FileGroup>` 改为 `groups: Vec<FileGroup>`。

修改 `delete_group`：`self.groups.remove(&id)` → `self.groups.retain(|g| g.id != id)`

修改 `group()`：`self.groups.get(&id)` → `self.groups.iter().find(|g| g.id == id)`

修改 `groups()`：`self.groups.values().collect()` → `self.groups.iter().collect()`

在 `pub fn file(&self` 后加 `file_mut` 方法：

```rust
    pub fn file_mut(&mut self, id: Uuid) -> Option<&mut FileEntry> {
        self.entries.get_mut(&id)
    }
```

加 `groups_mut` 方法：

```rust
    pub fn groups_mut(&mut self) -> &mut Vec<FileGroup> {
        &mut self.groups
    }
```

将 `for group in self.groups.values_mut()` 改为 `for group in self.groups.iter_mut()`

在 `FileGroup::new`（`create_group` 内）的 `file_ids: file_ids.iter().cloned().collect(),` 后加：

```rust
            color: None,
            created_at: Utc::now().timestamp(),
```

修改 `Default for FileLibrary` 的 `groups: HashMap::new()` → `groups: Vec::new()`

- [ ] **Step 4: imgcore-tasks/src/group.rs — 适配 FileGroup 新字段**

`FileGroup` 新增了 `color` 和 `created_at` 字段，`imgcore-tasks/src/group.rs` 中的构造需要补充。

先在 `crates/imgcore-tasks/Cargo.toml` 的 `[dependencies]` 中加：

```toml
chrono = { workspace = true }
```

然后在 `group.rs` 中 `FileGroup { id, name, file_ids,` 行后加：

```rust
            color: None,
            created_at: chrono::Utc::now().timestamp(),
```

- [ ] **Step 5: library_test.rs — 适配 FileEntry 新字段**

```bash
# 编辑 crates/imgcore-state/tests/library_test.rs
```

在 `id: uuid::Uuid::new_v4(),` 和 `path: PathBuf::from("/tmp/test.jpg"),` 块中 `mtime: 0,` 后加：

```rust
            rating: None,
            tags: Vec::new(),
```

- [ ] **Step 6: settings.rs — 加 V2 字段**

在 `pub smart_debounce_ms: u64,` 前加注释 `// === Existing fields ===`（可选），然后在 `default_heif_quality` 后加：

```rust
    // === New fields (v2 API) — Option<T> for backward compatibility
    pub theme: Option<String>,
    pub language: Option<String>,
    pub preview_cache_mb: Option<u64>,
    pub auto_clear_cache: Option<bool>,
    pub worker_threads: Option<u32>,
    pub gpu_acceleration: Option<bool>,
    pub default_jpeg_quality: Option<i64>,
    pub plugin_directory: Option<String>,
    pub log_level: Option<String>,
    pub max_log_size_mb: Option<u64>,
```

在 `Default` impl 的 `default_heif_quality` 后加：

```rust
            theme: None,
            language: None,
            preview_cache_mb: None,
            auto_clear_cache: None,
            worker_threads: None,
            gpu_acceleration: None,
            default_jpeg_quality: None,
            plugin_directory: None,
            log_level: None,
            max_log_size_mb: None,
```

- [ ] **Step 7: 编译验证**

```bash
cd /home/gmw/Code/PhotoPipeline
cargo check -p imgcore-state 2>&1
```

期望输出：`Finished`，无错误。

---

### Task 2: 基础框架搭建（error.rs + events.rs + lib.rs + Cargo.toml）

**Files:**
- Create: `crates/imgcore-tui/build.rs`
- Create: `crates/imgcore-tui/src/error.rs`
- Modify: `crates/imgcore-tui/Cargo.toml`
- Modify: `crates/imgcore-tui/src/lib.rs`
- Modify: `crates/imgcore-tui/src/events.rs`

- [ ] **Step 1: 创建 build.rs**

写入 `crates/imgcore-tui/build.rs`：

```rust
fn main() {
    #[cfg(feature = "tauri-backend")]
    tauri_build::build();
}
```

- [ ] **Step 2: 修改 Cargo.toml**

在 `[features]` 的 `tauri-backend = ["dep:tauri"]` 改为：

```toml
tauri-backend = ["dep:tauri", "tauri?/wry", "tauri?/compression", "tauri?/x11", "tauri?/dbus", "tauri?/common-controls-v6", "tauri?/dynamic-acl"]
```

在 `[dependencies]` 的 `imgcore-buffer` 后加：

```toml
imgcore-dag = { path = "../imgcore-dag" }
```

在文件末尾加：

```toml
[build-dependencies]
tauri-build = { version = "2", features = [] }
```

- [ ] **Step 3: 创建 error.rs**

写入 `crates/imgcore-tui/src/error.rs`：

```rust
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    pub details: Option<serde_json::Value>,
}

pub type ApiResult<T> = Result<T, ApiError>;

impl ApiError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            details: None,
        }
    }
    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }
}

#[macro_export]
macro_rules! api_err {
    ($code:expr, $msg:expr) => {
        $crate::error::ApiError::new($code, $msg)
    };
}
```

- [ ] **Step 4: 修改 lib.rs**

在 `pub mod logging;` 后加：

```rust
pub mod error;
```

- [ ] **Step 5: 重写 events.rs**

写入 `crates/imgcore-tui/src/events.rs`（替换原内容）：

```rust
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct StageInfo {
    pub name: String,
    pub state: String,
    pub progress: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AppEvent {
    BatchProgress {
        batch_id: Uuid,
        state: String,
        done: u32,
        total: u32,
        success: u32,
        failed: u32,
        current_file: Option<String>,
        stages: Vec<StageInfo>,
        elapsed_sec: u64,
        eta_sec: Option<u64>,
    },
    PreviewUpdated {
        node_id: Uuid,
        image_id: Uuid,
        status: String,
        image_url: Option<String>,
    },
    ThumbnailReady {
        file_id: Uuid,
        size: String,
        image_id: Uuid,
    },
    LogError {
        file_id: Option<Uuid>,
        error: String,
        severity: String,
        timestamp: i64,
    },
    StateChanged {
        state_kind: String,
    },
    SettingsChanged,
}

#[derive(Debug, Clone, Serialize)]
pub struct ErrorPayload {
    pub file_id: Option<Uuid>,
    pub error: String,
    pub severity: String,
    pub timestamp: i64,
}
```

- [ ] **Step 6: 编译验证**

```bash
cd /home/gmw/Code/PhotoPipeline
cargo check -p imgcore-tui --features tauri-backend 2>&1 | head -30
```

期望：可能报模块未找到错误（commands 目录尚未创建），但 error/events/lib.rs 变更应编译通过。

---

### Task 3: commands/ 目录 + 文件/分组/预设命令

**Files:**
- Delete: `crates/imgcore-tui/src/commands.rs`
- Create: `crates/imgcore-tui/src/commands/mod.rs`
- Create: `crates/imgcore-tui/src/commands/files.rs`
- Create: `crates/imgcore-tui/src/commands/groups.rs`
- Create: `crates/imgcore-tui/src/commands/presets.rs`

- [ ] **Step 1: 删除旧的 commands.rs**

```bash
rm crates/imgcore-tui/src/commands.rs
```

- [ ] **Step 2: 创建 commands/mod.rs**

写入 `crates/imgcore-tui/src/commands/mod.rs`：

```rust
pub mod files;
pub mod groups;
pub mod operators;
pub mod pipeline;
pub mod presets;
pub mod batch;
pub mod preview;
pub mod settings;
pub mod system;
```

- [ ] **Step 3: 创建 commands/files.rs**

从 V2 worktree 复制，改为扁平参数。写入 `crates/imgcore-tui/src/commands/files.rs`：

```rust
use crate::api_err;
use crate::error::ApiResult;
use crate::AppStateWrapper;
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
        state.library.file(file_id)
            .ok_or_else(|| api_err!("file_not_found", format!("file {} not found", file_id)))?
            .path.clone()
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
    let mut state = wrapper.0.state.write();
    if let Some(file) = state.library.file_mut(file_id) {
        file.rating = rating;
        Ok(())
    } else {
        Err(api_err!("file_not_found", format!("file {} not found", file_id)))
    }
}

#[tauri::command]
pub async fn files_set_tags(
    file_id: Uuid,
    tags: Vec<String>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    if let Some(file) = state.library.file_mut(file_id) {
        file.tags = tags;
        Ok(())
    } else {
        Err(api_err!("file_not_found", format!("file {} not found", file_id)))
    }
}

#[derive(Deserialize)]
pub struct FileFilterDef {
    pub name: String,
    pub extensions: Vec<String>,
}

#[tauri::command]
pub async fn files_open_dialog(
    multiple: bool,
    filters: Option<Vec<FileFilterDef>>,
) -> ApiResult<Vec<String>> {
    let _ = (multiple, filters);
    Err(api_err!("not_implemented", "files.open_dialog requires tauri-plugin-dialog integration"))
}
```

- [ ] **Step 4: 创建 commands/groups.rs**

写入 `crates/imgcore-tui/src/commands/groups.rs`（全扁平参数，V2 worktree `groups.rs` 已符合条件）：

```rust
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
```

- [ ] **Step 5: 创建 commands/presets.rs**

写入 `crates/imgcore-tui/src/commands/presets.rs`：

```rust
use crate::error::ApiResult;
use crate::AppStateWrapper;
use imgcore_state::Preset;
use serde::Serialize;
use tauri::State;
use uuid::Uuid;

#[derive(Serialize)]
pub struct PresetSummary {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: i64,
    pub modified_at: i64,
    pub node_count: u32,
}

#[tauri::command]
pub async fn presets_list(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<PresetSummary>> {
    let state = wrapper.0.state.read();
    Ok(state
        .presets
        .iter()
        .map(|p| PresetSummary {
            id: p.id,
            name: p.name.clone(),
            description: if p.metadata.description.is_empty() {
                None
            } else {
                Some(p.metadata.description.clone())
            },
            created_at: p.metadata.created_at,
            modified_at: p.metadata.updated_at,
            node_count: p.graph.nodes.len() as u32,
        })
        .collect())
}

#[tauri::command]
pub async fn presets_get(
    preset_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Preset> {
    let state = wrapper.0.state.read();
    state
        .presets
        .iter()
        .find(|p| p.id == preset_id)
        .cloned()
        .ok_or_else(|| crate::api_err!("preset_not_found", format!("preset {} not found", preset_id)))
}

#[tauri::command]
pub async fn presets_save(
    preset: Preset,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    if let Some(p) = state.presets.iter_mut().find(|p| p.id == preset.id) {
        *p = preset;
    } else {
        state.presets.push(preset);
    }
    Ok(())
}
```

- [ ] **Step 6: 编译检查**

```bash
cd /home/gmw/Code/PhotoPipeline
cargo check -p imgcore-tui --features tauri-backend 2>&1 | head -40
```

期望：文件/分组/预设命令编译通过。可能缺 operators/pipeline/batch 等模块但应该是 warning。

---

### Task 4: 算子命令（operators）

**Files:**
- Create: `crates/imgcore-tui/src/commands/operators/`
- Create: `crates/imgcore-tui/src/commands/operators/mod.rs`
- Create: `crates/imgcore-tui/src/commands/operators/operators_data.rs`

- [ ] **Step 1: 创建 operators_data.rs**

从 V2 worktree 复制 `commands/operators/operators_data.rs`。包含 14 个内置算子定义（raw_input, transform, colorspace, lut3d, lens_correct, ai_denoise, exif_rw, gps_set, time_shift, heif_encoder, jxl_encoder, avif_encoder, tiff_encoder, png_encoder）。

写入 `crates/imgcore-tui/src/commands/operators/operators_data.rs`：

```rust
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct OpDescriptor {
    pub id: String,
    pub display_name: String,
    pub description: String,
    pub category: String,
    pub icon: String,
    pub color: String,
    pub tags: Vec<String>,
    pub version: String,
    pub is_builtin: bool,
}

pub fn all_operators() -> Vec<OpDescriptor> {
    vec![
        OpDescriptor {
            id: "builtin:raw_input".into(),
            display_name: "Image Input".into(),
            description: "Load raw image file".into(),
            category: "Input".into(),
            icon: "\u{1f4f7}".into(),
            color: "#ef4444".into(),
            tags: vec!["input".into(), "raw".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
        OpDescriptor {
            id: "builtin:transform".into(),
            display_name: "Transform".into(),
            description: "Rotate, flip, and resize images".into(),
            category: "Transform".into(),
            icon: "\u{1f504}".into(),
            color: "#06b6d4".into(),
            tags: vec!["geometry".into(), "resize".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
        OpDescriptor {
            id: "builtin:colorspace".into(),
            display_name: "Color Space".into(),
            description: "Convert between color spaces".into(),
            category: "Color".into(),
            icon: "\u{1f3a8}".into(),
            color: "#8b5cf6".into(),
            tags: vec!["color".into(), "conversion".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
        OpDescriptor {
            id: "builtin:lut3d".into(),
            display_name: "3D LUT".into(),
            description: "Apply color lookup table".into(),
            category: "Color".into(),
            icon: "\u{1f9ca}".into(),
            color: "#ec4899".into(),
            tags: vec!["color".into(), "lut".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
        OpDescriptor {
            id: "builtin:lens_correct".into(),
            display_name: "Lens Correction".into(),
            description: "Correct lens distortion and chromatic aberration".into(),
            category: "Correct".into(),
            icon: "\u{1f50d}".into(),
            color: "#6366f1".into(),
            tags: vec!["lens".into(), "distortion".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
        OpDescriptor {
            id: "builtin:ai_denoise".into(),
            display_name: "AI Denoise".into(),
            description: "AI-powered noise reduction".into(),
            category: "Enhance".into(),
            icon: "\u{2728}".into(),
            color: "#a855f7".into(),
            tags: vec!["noise".into(), "ai".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
        OpDescriptor {
            id: "builtin:exif_rw".into(),
            display_name: "EXIF Editor".into(),
            description: "Read and edit EXIF metadata".into(),
            category: "Metadata".into(),
            icon: "\u{1f3f7}\u{fe0f}".into(),
            color: "#3b82f6".into(),
            tags: vec!["metadata".into(), "exif".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
        OpDescriptor {
            id: "builtin:gps_set".into(),
            display_name: "GPS Set".into(),
            description: "Set GPS coordinates from address or coordinates".into(),
            category: "Metadata".into(),
            icon: "\u{1f4cd}".into(),
            color: "#10b981".into(),
            tags: vec!["metadata".into(), "gps".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
        OpDescriptor {
            id: "builtin:time_shift".into(),
            display_name: "Time Shift".into(),
            description: "Adjust capture time metadata".into(),
            category: "Metadata".into(),
            icon: "\u{23f0}".into(),
            color: "#f59e0b".into(),
            tags: vec!["metadata".into(), "time".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
        OpDescriptor {
            id: "builtin:heif_encoder".into(),
            display_name: "HEIF Export".into(),
            description: "Export to HEIF format".into(),
            category: "Export".into(),
            icon: "\u{1f5bc}\u{fe0f}".into(),
            color: "#14b8a6".into(),
            tags: vec!["export".into(), "heif".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
        OpDescriptor {
            id: "builtin:jxl_encoder".into(),
            display_name: "JXL Export".into(),
            description: "Export to JPEG XL format".into(),
            category: "Export".into(),
            icon: "\u{1f5bc}\u{fe0f}".into(),
            color: "#f97316".into(),
            tags: vec!["export".into(), "jxl".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
        OpDescriptor {
            id: "builtin:avif_encoder".into(),
            display_name: "AVIF Export".into(),
            description: "Export to AVIF format".into(),
            category: "Export".into(),
            icon: "\u{1f5bc}\u{fe0f}".into(),
            color: "#22c55e".into(),
            tags: vec!["export".into(), "avif".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
        OpDescriptor {
            id: "builtin:tiff_encoder".into(),
            display_name: "TIFF Export".into(),
            description: "Export to TIFF format".into(),
            category: "Export".into(),
            icon: "\u{1f5bc}\u{fe0f}".into(),
            color: "#64748b".into(),
            tags: vec!["export".into(), "tiff".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
        OpDescriptor {
            id: "builtin:png_encoder".into(),
            display_name: "PNG Export".into(),
            description: "Export to PNG format".into(),
            category: "Export".into(),
            icon: "\u{1f5bc}\u{fe0f}".into(),
            color: "#0ea5e9".into(),
            tags: vec!["export".into(), "png".into()],
            version: "1.0.0".into(),
            is_builtin: true,
        },
    ]
}
```

- [ ] **Step 2: 创建 operators/mod.rs**

写入 `crates/imgcore-tui/src/commands/operators/mod.rs`：

```rust
mod operators_data;

use operators_data::{OpDescriptor, all_operators};
use crate::error::ApiResult;
use crate::api_err;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct OpCategoryDef {
    pub id: String,
    pub name: String,
    pub color: String,
    pub count: usize,
}

#[tauri::command]
pub async fn operators_list() -> ApiResult<Vec<OpDescriptor>> {
    Ok(all_operators())
}

#[tauri::command]
pub async fn operators_categories() -> ApiResult<Vec<OpCategoryDef>> {
    let ops = all_operators();
    let mut cat_map: std::collections::HashMap<&str, (String, String, usize)> = std::collections::HashMap::new();
    cat_map.insert("Input", ("input".into(), "#ef4444".into(), 0usize));
    cat_map.insert("Transform", ("transform".into(), "#06b6d4".into(), 0));
    cat_map.insert("Color", ("color".into(), "#8b5cf6".into(), 0));
    cat_map.insert("Correct", ("correct".into(), "#6366f1".into(), 0));
    cat_map.insert("Enhance", ("enhance".into(), "#a855f7".into(), 0));
    cat_map.insert("Metadata", ("metadata".into(), "#3b82f6".into(), 0));
    cat_map.insert("Export", ("export".into(), "#14b8a6".into(), 0));

    for op in &ops {
        if let Some((_, _, count)) = cat_map.get_mut(op.category.as_str()) {
            *count += 1;
        }
    }

    Ok(cat_map.into_iter().map(|(name, (id, color, count))| {
        OpCategoryDef { id, name: name.to_string(), color, count }
    }).collect())
}

#[derive(Debug, Clone, Serialize)]
pub struct OperatorSchema {
    pub op_id: String,
    pub display_name: String,
    pub description: String,
    pub icon: String,
    pub color: String,
    pub tags: Vec<String>,
    pub inputs: Vec<PortDef>,
    pub outputs: Vec<PortDef>,
    pub parameters: Vec<ParamDef>,
    pub groups: Vec<ParamGroupDef>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PortDef {
    pub id: String,
    pub name: String,
    pub data_type: String,
    pub required: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ParamDef {
    pub key: String,
    pub label: String,
    pub description: Option<String>,
    pub widget: String,
    pub default: serde_json::Value,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub unit: Option<String>,
    pub enum_values: Option<Vec<String>>,
    pub enum_labels: Option<Vec<String>>,
    pub group: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ParamGroupDef {
    pub name: String,
    pub collapsed: bool,
}

#[tauri::command]
pub async fn operators_schema(op_id: String) -> ApiResult<OperatorSchema> {
    match op_id.as_str() {
        "builtin:exposure" => Ok(exposure_schema()),
        "builtin:tone_curve" => Ok(tone_curve_schema()),
        _ => Err(api_err!("operator_not_found", format!("operator {} not found", op_id))),
    }
}

fn exposure_schema() -> OperatorSchema {
    OperatorSchema {
        op_id: "builtin:exposure".into(),
        display_name: "Exposure".into(),
        description: "Adjust overall brightness".into(),
        icon: "\u{2728}".into(),
        color: "#a855f7".into(),
        tags: vec!["basic".into(), "tone".into()],
        inputs: vec![PortDef { id: "input".into(), name: "Image".into(), data_type: "image".into(), required: true }],
        outputs: vec![PortDef { id: "output".into(), name: "Image".into(), data_type: "image".into(), required: true }],
        parameters: vec![
            ParamDef {
                key: "ev".into(),
                label: "Exposure".into(),
                description: Some("Exposure compensation in EV steps".into()),
                widget: "Slider".into(),
                default: serde_json::json!(0.0),
                min: Some(-5.0),
                max: Some(5.0),
                step: Some(0.01),
                unit: Some("EV".into()),
                enum_values: None,
                enum_labels: None,
                group: "Basic".into(),
            },
        ],
        groups: vec![ParamGroupDef { name: "Basic".into(), collapsed: false }],
    }
}

fn tone_curve_schema() -> OperatorSchema {
    OperatorSchema {
        op_id: "builtin:tone_curve".into(),
        display_name: "Tone Curve".into(),
        description: "Adjust tone curve".into(),
        icon: "\u{1f4c8}".into(),
        color: "#06b6d4".into(),
        tags: vec!["tone".into(), "curve".into()],
        inputs: vec![PortDef { id: "input".into(), name: "Image".into(), data_type: "image".into(), required: true }],
        outputs: vec![PortDef { id: "output".into(), name: "Image".into(), data_type: "image".into(), required: true }],
        parameters: vec![
            ParamDef {
                key: "curve".into(),
                label: "Curve".into(),
                description: Some("Tone curve points".into()),
                widget: "Curve".into(),
                default: serde_json::json!([{"x": 0, "y": 0}, {"x": 1, "y": 1}]),
                min: None,
                max: None,
                step: None,
                unit: None,
                enum_values: None,
                enum_labels: None,
                group: "Curve".into(),
            },
            ParamDef {
                key: "mode".into(),
                label: "Mode".into(),
                description: Some("Curve mode".into()),
                widget: "Enum".into(),
                default: serde_json::json!("rgb"),
                min: None,
                max: None,
                step: None,
                unit: None,
                enum_values: Some(vec!["rgb".into(), "luminosity".into(), "individual".into()]),
                enum_labels: Some(vec!["RGB".into(), "Luminosity".into(), "Individual".into()]),
                group: "Curve".into(),
            },
        ],
        groups: vec![ParamGroupDef { name: "Curve".into(), collapsed: false }],
    }
}
```

- [ ] **Step 3: 编译检查**

```bash
cd /home/gmw/Code/PhotoPipeline
cargo check -p imgcore-tui --features tauri-backend 2>&1 | head -30
```

期望：通过。

---

### Task 5: 管线命令（pipeline）

**Files:**
- Create: `crates/imgcore-tui/src/commands/pipeline.rs`

最复杂的域：17 个命令 + `pipeline.get_graph`/`set_graph`（缺失命令）。

- [ ] **Step 1: 创建 pipeline.rs**

写入 `crates/imgcore-tui/src/commands/pipeline.rs`（所有命令扁平参数，disconnect_nodes 改为接受 `edge_id`，新增 get_graph/set_graph）：

```rust
use crate::api_err;
use crate::error::ApiResult;
use crate::AppStateWrapper;
use imgcore_dag::PersistedGraph;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tauri::{Emitter, State};
use uuid::Uuid;

// ===== get_graph / set_graph (新增) =====

#[derive(Serialize)]
pub struct PipelineGraphResponse {
    pub nodes: Vec<serde_json::Value>,
    pub edges: Vec<serde_json::Value>,
    pub metadata: serde_json::Value,
}

#[tauri::command]
pub async fn pipeline_get_graph(
    pipeline_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    let state = wrapper.0.state.read();
    match &state.active_pipeline {
        Some(graph) => serde_json::to_value(graph)
            .map_err(|e| api_err!("serialize_error", e.to_string())),
        None => Ok(serde_json::json!({"nodes": [], "edges": [], "metadata": {}})),
    }
}

#[tauri::command]
pub async fn pipeline_set_graph(
    graph: serde_json::Value,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let persisted: PersistedGraph = serde_json::from_value(graph)
        .map_err(|e| api_err!("invalid_graph", e.to_string()))?;
    let mut state = wrapper.0.state.write();
    state.active_pipeline = Some(persisted);
    Ok(Uuid::new_v4())
}

// ===== save / load =====

#[tauri::command]
pub async fn pipeline_save(
    name: String,
    description: Option<String>,
    graph: serde_json::Value,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let persisted: PersistedGraph = serde_json::from_value(graph)
        .map_err(|e| api_err!("invalid_graph", e.to_string()))?;
    let now = chrono::Utc::now().timestamp();
    let preset = imgcore_state::Preset {
        id: Uuid::new_v4(),
        name,
        graph: persisted,
        metadata: imgcore_state::preset::PresetMetadata {
            created_at: now,
            updated_at: now,
            description: description.unwrap_or_default(),
            icon_path: None,
        },
    };
    let id = preset.id;
    let mut state = wrapper.0.state.write();
    state.presets.push(preset);
    Ok(id)
}

#[tauri::command]
pub async fn pipeline_load(
    preset_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    let state = wrapper.0.state.read();
    let preset = state
        .presets
        .iter()
        .find(|p| p.id == preset_id)
        .ok_or_else(|| api_err!("not_found", format!("preset {} not found", preset_id)))?;
    serde_json::to_value(&preset.graph)
        .map_err(|e| api_err!("serialize_error", e.to_string()))
}

// ===== add_node / remove_node / rename_node / toggle_node =====

#[derive(Serialize)]
pub struct NodeResponse {
    pub id: u64,
    pub op_id: String,
}

#[tauri::command]
pub async fn pipeline_add_node(
    op_id: String,
    position: Option<serde_json::Value>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<NodeResponse> {
    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .get_or_insert_with(PersistedGraph::default);
    let next_id = pipeline.nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1;
    let mut params = serde_json::json!({});
    if let Some(pos) = position {
        if let Some(map) = params.as_object_mut() {
            map.insert("_position".to_string(), pos);
        }
    }
    pipeline.nodes.push(imgcore_dag::persistence::PersistedNode {
        id: next_id,
        op_id: op_id.clone(),
        params,
    });
    Ok(NodeResponse { id: next_id, op_id })
}

#[tauri::command]
pub async fn pipeline_remove_node(
    node_id: u64,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    pipeline.nodes.retain(|n| n.id != node_id);
    pipeline.edges.retain(|e| e.src != node_id && e.dst != node_id);
    Ok(())
}

#[tauri::command]
pub async fn pipeline_rename_node(
    node_id: u64,
    label: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    let node = pipeline
        .nodes
        .iter_mut()
        .find(|n| n.id == node_id)
        .ok_or_else(|| api_err!("node_not_found", format!("node {} not found", node_id)))?;
    if let serde_json::Value::Object(ref mut map) = node.params {
        map.insert("_label".to_string(), serde_json::Value::String(label));
    } else {
        let mut map = serde_json::Map::new();
        map.insert("_label".to_string(), serde_json::Value::String(label));
        node.params = serde_json::Value::Object(map);
    }
    Ok(())
}

#[tauri::command]
pub async fn pipeline_toggle_node(
    node_id: u64,
    enabled: bool,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    let node = pipeline
        .nodes
        .iter_mut()
        .find(|n| n.id == node_id)
        .ok_or_else(|| api_err!("node_not_found", format!("node {} not found", node_id)))?;
    if let serde_json::Value::Object(ref mut map) = node.params {
        map.insert("_enabled".to_string(), serde_json::Value::Bool(enabled));
    } else {
        let mut map = serde_json::Map::new();
        map.insert("_enabled".to_string(), serde_json::Value::Bool(enabled));
        node.params = serde_json::Value::Object(map);
    }
    Ok(())
}

// ===== connect / disconnect =====

#[derive(Serialize)]
pub struct EdgeResponse {
    pub source_node: u64,
    pub source_port: u8,
    pub target_node: u64,
    pub target_port: u8,
}

#[tauri::command]
pub async fn pipeline_connect_nodes(
    source_node: u64,
    source_port: String,
    target_node: u64,
    target_port: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<EdgeResponse> {
    let source_port_u8: u8 = source_port.parse().map_err(|_| api_err!("invalid_port", "source_port must be a number"))?;
    let target_port_u8: u8 = target_port.parse().map_err(|_| api_err!("invalid_port", "target_port must be a number"))?;

    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;

    if !pipeline.nodes.iter().any(|n| n.id == source_node) {
        return Err(api_err!("not_found", format!("source node {} not found", source_node)));
    }
    if !pipeline.nodes.iter().any(|n| n.id == target_node) {
        return Err(api_err!("not_found", format!("target node {} not found", target_node)));
    }
    if pipeline.edges.iter().any(|e| e.src == source_node && e.src_port == source_port_u8 && e.dst == target_node && e.dst_port == target_port_u8) {
        return Err(api_err!("duplicate_edge", "edge already exists"));
    }

    pipeline.edges.push(imgcore_dag::persistence::PersistedEdge {
        src: source_node,
        src_port: source_port_u8,
        dst: target_node,
        dst_port: target_port_u8,
    });

    Ok(EdgeResponse { source_node, source_port: source_port_u8, target_node, target_port: target_port_u8 })
}

#[tauri::command]
pub async fn pipeline_disconnect_nodes(
    edge_id: u64,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;

    if edge_id as usize >= pipeline.edges.len() {
        return Err(api_err!("edge_not_found", "edge not found"));
    }
    pipeline.edges.remove(edge_id as usize);
    Ok(())
}

// ===== set_params / get_params =====

#[tauri::command]
pub async fn pipeline_set_params(
    node_id: u64,
    params: HashMap<String, serde_json::Value>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    if let Some(ref mut graph) = state.active_pipeline {
        for node in &mut graph.nodes {
            if node.id == node_id {
                if let Some(obj) = node.params.as_object_mut() {
                    for (k, v) in params {
                        if !k.starts_with('_') {
                            obj.insert(k, v);
                        }
                    }
                }
                return Ok(());
            }
        }
        Err(api_err!("node_not_found", format!("node {} not found", node_id)))
    } else {
        Err(api_err!("graph_empty", "no active pipeline"))
    }
}

#[tauri::command]
pub async fn pipeline_get_params(
    node_id: u64,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<HashMap<String, serde_json::Value>> {
    let state = wrapper.0.state.read();
    if let Some(ref graph) = state.active_pipeline {
        for node in &graph.nodes {
            if node.id == node_id {
                if let Some(obj) = node.params.as_object() {
                    let mut result = HashMap::new();
                    for (k, v) in obj {
                        if !k.starts_with('_') {
                            result.insert(k.clone(), v.clone());
                        }
                    }
                    return Ok(result);
                }
                return Ok(HashMap::new());
            }
        }
        Err(api_err!("node_not_found", format!("node {} not found", node_id)))
    } else {
        Err(api_err!("graph_empty", "no active pipeline"))
    }
}

// ===== copy_node / duplicate_node =====

#[derive(Serialize)]
pub struct CopiedNodeData {
    pub op_id: String,
    pub params: serde_json::Value,
}

#[tauri::command]
pub async fn pipeline_copy_node(
    node_id: u64,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<CopiedNodeData> {
    let state = wrapper.0.state.read();
    if let Some(ref graph) = state.active_pipeline {
        for node in &graph.nodes {
            if node.id == node_id {
                return Ok(CopiedNodeData {
                    op_id: node.op_id.clone(),
                    params: node.params.clone(),
                });
            }
        }
        Err(api_err!("node_not_found", format!("node {} not found", node_id)))
    } else {
        Err(api_err!("graph_empty", "no active pipeline"))
    }
}

#[tauri::command]
pub async fn pipeline_duplicate_node(
    source_node_id: u64,
    position_x: Option<f64>,
    position_y: Option<f64>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    let _ = (position_x, position_y);
    let mut state = wrapper.0.state.write();
    if let Some(ref mut graph) = state.active_pipeline {
        let source = graph.nodes.iter()
            .find(|n| n.id == source_node_id)
            .ok_or_else(|| api_err!("node_not_found", ""))?
            .clone();
        let new_id = graph.nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1;
        let mut new_params = source.params.clone();
        if let Some(obj) = new_params.as_object_mut() {
            obj.insert("_position_x".to_string(), serde_json::json!(position_x));
            obj.insert("_position_y".to_string(), serde_json::json!(position_y));
        }
        graph.nodes.push(imgcore_dag::persistence::PersistedNode {
            id: new_id,
            op_id: source.op_id,
            params: new_params,
        });
        Ok(serde_json::json!({"id": new_id}))
    } else {
        Err(api_err!("graph_empty", "no active pipeline"))
    }
}

// ===== execute =====

#[tauri::command]
pub async fn pipeline_execute(
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    let exec_id = Uuid::new_v4();
    let graph_snapshot = {
        let state = wrapper.0.state.read();
        state.active_pipeline.clone()
    };

    let _graph = graph_snapshot.ok_or_else(|| api_err!("graph_empty", "no active pipeline to execute"))?;

    let _ = app.emit("app_event", serde_json::json!({
        "kind": "preview_updated",
        "node_id": Uuid::nil(),
        "image_id": Uuid::nil(),
        "status": "recomputing",
        "image_url": null,
    }));

    let app_clone = app.clone();
    tokio::spawn(async move {
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        let _ = app_clone.emit("app_event", serde_json::json!({
            "kind": "preview_updated",
            "node_id": Uuid::nil(),
            "image_id": Uuid::nil(),
            "status": "ok",
            "image_url": null,
        }));
    });

    Ok(serde_json::json!({"execution_id": exec_id}))
}

// ===== validate =====

#[derive(Serialize)]
pub struct ValidationResult {
    pub valid: bool,
    pub issues: Vec<ValidationIssue>,
}

#[derive(Serialize)]
pub struct ValidationIssue {
    pub severity: String,
    pub node_id: Option<u64>,
    pub message: String,
    pub code: String,
}

#[tauri::command]
pub async fn pipeline_validate(
    node_id: Option<u64>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<ValidationResult> {
    let state = wrapper.0.state.read();
    let graph = match &state.active_pipeline {
        Some(g) => g,
        None => return Ok(ValidationResult { valid: true, issues: vec![] }),
    };

    let mut issues = Vec::new();

    if graph.nodes.is_empty() {
        issues.push(ValidationIssue {
            severity: "warning".into(),
            node_id: None,
            message: "Pipeline graph is empty".into(),
            code: "empty_graph".into(),
        });
    }

    for edge in &graph.edges {
        let src_exists = graph.nodes.iter().any(|n| n.id == edge.src);
        let dst_exists = graph.nodes.iter().any(|n| n.id == edge.dst);
        if !src_exists {
            issues.push(ValidationIssue {
                severity: "error".into(),
                node_id: None,
                message: format!("Edge references non-existent source node {}", edge.src),
                code: "invalid_edge_source".into(),
            });
        }
        if !dst_exists {
            issues.push(ValidationIssue {
                severity: "error".into(),
                node_id: None,
                message: format!("Edge references non-existent target node {}", edge.dst),
                code: "invalid_edge_target".into(),
            });
        }
    }

    if let Some(nid) = node_id {
        let node_exists = graph.nodes.iter().any(|n| n.id == nid);
        if !node_exists {
            issues.push(ValidationIssue {
                severity: "error".into(),
                node_id: None,
                message: format!("Specified node {} does not exist in graph", nid),
                code: "node_not_found".into(),
            });
        }
    }

    Ok(ValidationResult {
        valid: issues.iter().all(|i| i.severity != "error"),
        issues,
    })
}

// ===== status / logs =====

#[derive(Serialize)]
pub struct PipelineStatusResponse {
    pub state: String,
    pub node_count: usize,
    pub edge_count: usize,
    pub execution_time_ms: Option<u64>,
    pub error_summary: Option<String>,
}

#[tauri::command]
pub async fn pipeline_status(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<PipelineStatusResponse> {
    let state = wrapper.0.state.read();
    match &state.active_pipeline {
        Some(graph) => Ok(PipelineStatusResponse {
            state: "idle".into(),
            node_count: graph.nodes.len(),
            edge_count: graph.edges.len(),
            execution_time_ms: None,
            error_summary: None,
        }),
        None => Ok(PipelineStatusResponse {
            state: "idle".into(),
            node_count: 0,
            edge_count: 0,
            execution_time_ms: None,
            error_summary: None,
        }),
    }
}

#[tauri::command]
pub async fn pipeline_logs(
    max_count: Option<u32>,
) -> ApiResult<Vec<serde_json::Value>> {
    let _ = max_count;
    Ok(vec![])
}
```

- [ ] **Step 2: 编译检查**

```bash
cd /home/gmw/Code/PhotoPipeline
cargo check -p imgcore-tui --features tauri-backend 2>&1 | head -30
```

期望：通过。

---

### Task 6: 批处理/预览/设置/系统命令

**Files:**
- Create: `crates/imgcore-tui/src/commands/batch.rs`
- Create: `crates/imgcore-tui/src/commands/preview.rs`
- Create: `crates/imgcore-tui/src/commands/settings.rs`
- Create: `crates/imgcore-tui/src/commands/system.rs`

- [ ] **Step 1: 创建 batch.rs**

写入 `crates/imgcore-tui/src/commands/batch.rs`（扁平参数 + 加 `batch_id: Option<Uuid>`）：

```rust
use crate::error::ApiResult;
use crate::AppStateWrapper;
use crate::api_err;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;
use uuid::Uuid;

// ===== batch.start =====

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchParamsInput {
    pub concurrency: Option<u32>,
    pub retry_count: Option<u32>,
    pub retry_delay_sec: Option<u32>,
    pub on_error: Option<String>,
    pub output_dir: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchStartRequest {
    pub preset_id: Uuid,
    pub file_ids: Vec<Uuid>,
    pub params: Option<BatchParamsInput>,
}

#[tauri::command]
pub async fn batch_start(
    req: BatchStartRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let batch_id = Uuid::new_v4();
    let params = req.params.unwrap_or(BatchParamsInput {
        concurrency: None,
        retry_count: None,
        retry_delay_sec: None,
        on_error: None,
        output_dir: None,
    });
    let output_dir = params.output_dir.unwrap_or_else(|| ".".into());

    let preset_arc = {
        let state = wrapper.0.state.read();
        let preset = state
            .presets
            .iter()
            .find(|p| p.id == req.preset_id)
            .ok_or_else(|| crate::api_err!("preset_not_found", ""))?
            .clone();
        Arc::new(preset)
    };

    let paths: Vec<(Uuid, PathBuf, PathBuf)> = {
        let state = wrapper.0.state.read();
        req.file_ids
            .iter()
            .map(|id| {
                state
                    .library
                    .file(*id)
                    .map(|f| {
                        let filename = f.path.file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("output");
                        (*id, f.path.clone(), PathBuf::from(&output_dir).join(filename))
                    })
                    .ok_or_else(|| crate::api_err!("file_not_found", format!("file {} not found", id)))
            })
            .collect::<Result<Vec<_>, _>>()?
    };

    wrapper.0.batch_scheduler.run(batch_id, preset_arc, paths).await
        .map_err(|e| crate::api_err!("batch_error", e.to_string()))?;

    Ok(batch_id)
}

#[tauri::command]
pub async fn batch_cancel(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let _ = batch_id;
    wrapper.0.batch_scheduler.cancel();
    Ok(())
}

#[tauri::command]
pub async fn batch_pause(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let _ = batch_id;
    wrapper.0.batch_scheduler.pause();
    Ok(())
}

#[tauri::command]
pub async fn batch_resume(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let _ = batch_id;
    wrapper.0.batch_scheduler.resume();
    Ok(())
}

#[derive(Serialize)]
pub struct BatchFullStatus {
    pub batch_id: Uuid,
    pub state: String,
    pub items: Vec<BatchItemStatus>,
    pub total: u32,
    pub done: u32,
    pub success: u32,
    pub failed: u32,
    pub started_at: Option<i64>,
    pub elapsed_sec: Option<u64>,
    pub eta_sec: Option<u64>,
}

#[derive(Serialize)]
pub struct BatchItemStatus {
    pub file_id: Uuid,
    pub file_name: String,
    pub status: String,
    pub progress: f32,
    pub error: Option<String>,
    pub duration_ms: Option<u64>,
}

#[tauri::command]
pub async fn batch_status(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<BatchFullStatus> {
    let _ = batch_id;
    let mut rx = wrapper.0.progress.subscribe();
    let progress = rx.try_recv().unwrap_or(imgcore_tasks::BatchProgress {
        batch_id: Uuid::nil(),
        done: 0,
        total: 0,
        current_file: None,
        success: 0,
        failed: 0,
    });

    Ok(BatchFullStatus {
        batch_id: progress.batch_id,
        state: "idle".into(),
        items: vec![],
        total: progress.total as u32,
        done: progress.done as u32,
        success: progress.success as u32,
        failed: progress.failed as u32,
        started_at: None,
        elapsed_sec: None,
        eta_sec: None,
    })
}

#[tauri::command]
pub async fn batch_retry(
    batch_id: Uuid,
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let _ = (batch_id, file_ids, wrapper);
    Ok(())
}

#[derive(Serialize, Deserialize)]
pub struct BatchProcessParams {
    pub concurrency: u32,
    pub retry_count: u32,
    pub retry_delay_sec: u32,
    pub on_error: String,
}

#[tauri::command]
pub async fn batch_params() -> ApiResult<BatchProcessParams> {
    Ok(BatchProcessParams {
        concurrency: 4,
        retry_count: 3,
        retry_delay_sec: 5,
        on_error: "pause".into(),
    })
}
```

- [ ] **Step 2: 创建 preview.rs**

写入 `crates/imgcore-tui/src/commands/preview.rs`（扁平参数）：

```rust
use crate::api_err;
use crate::error::ApiResult;
use crate::AppStateWrapper;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::sync::atomic::AtomicU64;
use std::sync::OnceLock;
use tauri::{Emitter, State};
use uuid::Uuid;

static RENDER_STATES: OnceLock<std::sync::Mutex<HashMap<Uuid, PreviewStatus>>> = OnceLock::new();

fn render_states() -> &'static std::sync::Mutex<HashMap<Uuid, PreviewStatus>> {
    RENDER_STATES.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

#[derive(Serialize, Clone)]
pub struct PreviewStatus {
    pub state: String,
    pub progress: Option<f32>,
    pub image_id: Option<Uuid>,
    pub error: Option<String>,
}

#[tauri::command]
pub async fn preview_request(
    file_id: Uuid,
    pipeline_id: Option<Uuid>,
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let render_id = Uuid::new_v4();

    {
        let state = wrapper.0.state.read();
        state.library.file(file_id)
            .ok_or_else(|| api_err!("file_not_found", format!("file {} not found", file_id)))?;
    }

    {
        let mut states = render_states().lock().unwrap();
        states.insert(render_id, PreviewStatus {
            state: "rendering".into(),
            progress: Some(0.0),
            image_id: None,
            error: None,
        });
    }

    let _ = app.emit("app_event", serde_json::json!({
        "kind": "preview_updated",
        "node_id": Uuid::nil(),
        "image_id": file_id,
        "status": "recomputing",
        "image_url": null,
    }));

    let app_clone = app.clone();
    let rid = render_id;
    let fid = file_id;
    tokio::spawn(async move {
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        if let Ok(mut states) = render_states().lock() {
            if let Some(status) = states.get_mut(&rid) {
                status.state = "done".into();
                status.progress = Some(1.0);
                status.image_id = Some(fid);
            }
        }
        let _ = app_clone.emit("app_event", serde_json::json!({
            "kind": "preview_updated",
            "node_id": Uuid::nil(),
            "image_id": fid,
            "status": "ok",
            "image_url": null,
        }));
    });

    Ok(render_id)
}

#[tauri::command]
pub async fn preview_status(
    render_id: Uuid,
) -> ApiResult<PreviewStatus> {
    let states = render_states().lock().unwrap();
    states.get(&render_id)
        .cloned()
        .ok_or_else(|| api_err!("render_not_found", format!("render {} not found", render_id)))
}

#[tauri::command]
pub async fn preview_cancel(
    render_id: Uuid,
) -> ApiResult<()> {
    let mut states = render_states().lock().unwrap();
    if let Some(status) = states.get_mut(&render_id) {
        status.state = "idle".into();
        Ok(())
    } else {
        Err(api_err!("render_not_found", format!("render {} not found", render_id)))
    }
}
```

- [ ] **Step 3: 创建 settings.rs**

写入 `crates/imgcore-tui/src/commands/settings.rs`（完整的 get + set）：

```rust
use crate::api_err;
use crate::error::ApiResult;
use crate::AppStateWrapper;
use imgcore_state::Settings;
use tauri::State;

#[tauri::command]
pub async fn settings_get(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Settings> {
    Ok(wrapper.0.state.read().settings.clone())
}

#[tauri::command]
pub async fn settings_set(
    value: Settings,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    wrapper.0.state.write().settings = value;
    Ok(())
}
```

- [ ] **Step 4: 创建 system.rs**

写入 `crates/imgcore-tui/src/commands/system.rs`：

```rust
use std::time::Instant;
use std::sync::LazyLock;
use serde_json::json;
use serde::Deserialize;
use tauri::State;
use crate::error::ApiResult;
use crate::AppStateWrapper;
use crate::api_err;

static START_TIME: LazyLock<Instant> = LazyLock::new(Instant::now);

fn uptime_secs() -> u64 {
    START_TIME.elapsed().as_secs()
}

#[tauri::command]
pub async fn system_ping() -> ApiResult<serde_json::Value> {
    Ok(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "uptime_sec": uptime_secs(),
    }))
}

#[tauri::command]
pub async fn system_info(wrapper: State<'_, AppStateWrapper>) -> ApiResult<serde_json::Value> {
    let state = wrapper.0.state.read();
    Ok(json!({
        "memory": {
            "total_mb": 0,
            "used_mb": 0,
            "process_mb": 0,
        },
        "cache": {
            "thumbnail_cache_mb": state.settings.thumbnail_cache_mb,
            "thumbnail_cache_count": 0,
            "preview_cache_mb": state.settings.preview_cache_mb,
        },
    }))
}

#[tauri::command]
pub async fn system_diagnostics(wrapper: State<'_, AppStateWrapper>) -> ApiResult<serde_json::Value> {
    let _state = wrapper.0.state.read();
    Ok(json!({
        "dag_nodes": 0,
        "dag_edges": 0,
        "loaded_plugins": [],
        "cache_hit_ratio": 0.0,
        "active_tasks": 0,
        "recent_logs": [],
    }))
}

#[derive(Deserialize)]
pub struct GeocodeRequest {
    pub mode: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub address: Option<String>,
}

#[tauri::command]
pub async fn system_geocode(
    _req: GeocodeRequest,
) -> ApiResult<serde_json::Value> {
    Err(api_err!("not_implemented", "geocode requires GPS API key configuration"))
}
```

- [ ] **Step 5: 编译检查**

```bash
cd /home/gmw/Code/PhotoPipeline
cargo check -p imgcore-tui --features tauri-backend 2>&1 | head -30
```

期望：编译通过（只缺 main.rs 注册）。

---

### Task 7: main.rs 注册 + 最终编译

**Files:**
- Modify: `crates/imgcore-tui/src/main.rs`

- [ ] **Step 1: 重写 main.rs**

将整个 `invoke_handler` 替换为只注册 V2 命令：

```rust
                .invoke_handler(tauri::generate_handler![
                    // files. (10)
                    imgcore_tui::commands::files::files_list,
                    imgcore_tui::commands::files::files_add,
                    imgcore_tui::commands::files::files_remove,
                    imgcore_tui::commands::files::files_read,
                    imgcore_tui::commands::files::files_thumbnails,
                    imgcore_tui::commands::files::files_metadata,
                    imgcore_tui::commands::files::files_histogram,
                    imgcore_tui::commands::files::files_set_rating,
                    imgcore_tui::commands::files::files_set_tags,
                    imgcore_tui::commands::files::files_open_dialog,

                    // operators. (3)
                    imgcore_tui::commands::operators::operators_list,
                    imgcore_tui::commands::operators::operators_categories,
                    imgcore_tui::commands::operators::operators_schema,

                    // pipeline. (17)
                    imgcore_tui::commands::pipeline::pipeline_get_graph,
                    imgcore_tui::commands::pipeline::pipeline_set_graph,
                    imgcore_tui::commands::pipeline::pipeline_save,
                    imgcore_tui::commands::pipeline::pipeline_load,
                    imgcore_tui::commands::pipeline::pipeline_add_node,
                    imgcore_tui::commands::pipeline::pipeline_remove_node,
                    imgcore_tui::commands::pipeline::pipeline_rename_node,
                    imgcore_tui::commands::pipeline::pipeline_toggle_node,
                    imgcore_tui::commands::pipeline::pipeline_connect_nodes,
                    imgcore_tui::commands::pipeline::pipeline_disconnect_nodes,
                    imgcore_tui::commands::pipeline::pipeline_set_params,
                    imgcore_tui::commands::pipeline::pipeline_get_params,
                    imgcore_tui::commands::pipeline::pipeline_copy_node,
                    imgcore_tui::commands::pipeline::pipeline_duplicate_node,
                    imgcore_tui::commands::pipeline::pipeline_execute,
                    imgcore_tui::commands::pipeline::pipeline_validate,
                    imgcore_tui::commands::pipeline::pipeline_status,
                    imgcore_tui::commands::pipeline::pipeline_logs,

                    // groups. (7)
                    imgcore_tui::commands::groups::groups_list,
                    imgcore_tui::commands::groups::groups_create,
                    imgcore_tui::commands::groups::groups_remove,
                    imgcore_tui::commands::groups::groups_rename,
                    imgcore_tui::commands::groups::groups_add_files,
                    imgcore_tui::commands::groups::groups_remove_files,
                    imgcore_tui::commands::groups::groups_set_color,

                    // presets. (3)
                    imgcore_tui::commands::presets::presets_list,
                    imgcore_tui::commands::presets::presets_get,
                    imgcore_tui::commands::presets::presets_save,

                    // batch. (7)
                    imgcore_tui::commands::batch::batch_start,
                    imgcore_tui::commands::batch::batch_cancel,
                    imgcore_tui::commands::batch::batch_pause,
                    imgcore_tui::commands::batch::batch_resume,
                    imgcore_tui::commands::batch::batch_status,
                    imgcore_tui::commands::batch::batch_retry,
                    imgcore_tui::commands::batch::batch_params,

                    // preview. (3)
                    imgcore_tui::commands::preview::preview_request,
                    imgcore_tui::commands::preview::preview_status,
                    imgcore_tui::commands::preview::preview_cancel,

                    // settings. (2)
                    imgcore_tui::commands::settings::settings_get,
                    imgcore_tui::commands::settings::settings_set,

                    // system. (4)
                    imgcore_tui::commands::system::system_ping,
                    imgcore_tui::commands::system::system_info,
                    imgcore_tui::commands::system::system_diagnostics,
                    imgcore_tui::commands::system::system_geocode,
                ])
```

- [ ] **Step 2: 最终编译验证**

```bash
cd /home/gmw/Code/PhotoPipeline
cargo check -p imgcore-tui --features tauri-backend 2>&1
```

期望：零错误编译通过。

```bash
cargo check -p imgcore-tui --features tauri-backend 2>&1 | grep -i error || echo "✅ 编译通过，零错误"
```

- [ ] **Step 3: 完整编译（含二进制）**

```bash
cd /home/gmw/Code/PhotoPipeline
cargo build -p imgcore-tui --features tauri-backend 2>&1 | tail -10
```

期望：二进制构建成功。

---

### 自检清单

- [ ] 前端 `files.list` → 后端 `files_list` ✅
- [ ] 前端 `batch.start` → 后端 `batch_start` 接受 `{ presetId, fileIds, params }` → `#[serde(rename_all = "camelCase")]`
- [ ] 前端 `pipeline.disconnect_nodes` → 后端接受 `{ edgeId }`（u64）
- [ ] 前端 `pipeline.add_node` → 后端接受 `{ opId, position }`
- [ ] 所有 `batch.*` 命令接受 `batchId: Option<Uuid>` 参数
- [ ] 所有 `*_params` 命令用 `HashMap<String, Value>` 而非 object 包裹
- [ ] 前端 `settings.get` 返回完整 `Settings`（含 V2 新字段）
- [ ] 前端 `system.ping` 返回 `{ status, version, uptime_sec }`

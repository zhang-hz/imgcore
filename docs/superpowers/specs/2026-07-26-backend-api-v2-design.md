# 后端 API v2 设计

> 版本: 1.0
> 状态: 设计稿
> 最后更新: 2026-07-26
> 对应 GUI: 10 个组件全面重新设计 (2026-07-26 系列)
> 转换策略: 全量重构，REST-style 命名

---

## 目录

1. [设计原则](#1-设计原则)
2. [功能-接口总对应表](#2-功能-接口总对应表)
3. [接口详细设计](#3-接口详细设计)
   - 3.1 `files.` — 文件管理
   - 3.2 `operators.` — 算子/插件
   - 3.3 `pipeline.` — DAG 管线
   - 3.4 `groups.` — 文件分组
   - 3.5 `presets.` — 管线预设
   - 3.6 `batch.` — 批处理
   - 3.7 `preview.` — 图像预览
   - 3.8 `settings.` — 应用设置
   - 3.9 `system.` — 系统状态
4. [事件系统设计](#4-事件系统设计)
5. [统一错误处理](#5-统一错误处理)
6. [Settings 结构扩展](#6-settings-结构扩展)
7. [迁移计划](#7-迁移计划)

---

## 1. 设计原则

1. **REST-style 命名**: `{domain}.{action}` — 按功能域分组
2. **全量重构**: 废弃旧 22 个命令，全新设计约 55 个命令 + 6 种事件
3. **前驱后端驱动**: 前端零硬编码，所有参数 Schema 由后端生成
4. **统一错误格式**: 所有命令返回 `ApiResult<T>` 包装
5. **单向数据流**: invoke（前端→请求）+ event（后端→推送）明确分工
6. **Schema 驱动**: ParameterPanel 的 14 种 Widget 完全由后端 JSON Schema 驱动
7. **YAGNI**: 只设计前端 GUI 已验证需要的功能

### 新旧命名映射对照

```
旧 22 个扁平命令 → 新 9 域 REST-style

list_files        → files.list
add_files         → files.add
remove_files      → files.remove
read_file         → files.read
read_thumbnails   → files.thumbnails
(NEW)             → files.metadata
(NEW)             → files.histogram
(NEW)             → files.set_rating
(NEW)             → files.set_tags
(NEW)             → files.open_dialog

(NEW)             → operators.list
(NEW)             → operators.categories
(NEW)             → operators.schema

(NEW)             → pipeline.get_graph
(NEW)             → pipeline.set_graph
(NEW)             → pipeline.save
(NEW)             → pipeline.load
(NEW)             → pipeline.add_node
(NEW)             → pipeline.remove_node
(NEW)             → pipeline.connect_nodes
(NEW)             → pipeline.disconnect_nodes
(NEW)             → pipeline.rename_node
(NEW)             → pipeline.copy_node
(NEW)             → pipeline.duplicate_node
(NEW)             → pipeline.toggle_node
set_dag_param     → pipeline.set_params ⚠️ 修复 no-op
(NEW)             → pipeline.get_params
(NEW)             → pipeline.execute
(NEW)             → pipeline.validate
get_dag_state     → pipeline.status ❌ 修复 stub
get_error_log     → pipeline.logs ❌ 修复 stub

create_group      → groups.create
delete_group      → groups.remove
list_groups       → groups.list
(NEW)             → groups.rename
add_to_group      → groups.add_files ❌ 修复 stub
(NEW)             → groups.remove_files
(NEW)             → groups.set_color

save_preset       → presets.save
get_preset        → presets.get
list_presets      → presets.list

run_batch         → batch.start
run_batch_cancel  → batch.cancel
(NEW)             → batch.pause
(NEW)             → batch.resume
get_batch_state   → batch.status ❌ 修复 stub
(NEW)             → batch.retry

(NEW)             → preview.request
(NEW)             → preview.status
(NEW)             → preview.cancel

get_settings      → settings.get
set_settings      → settings.set

(NEW)             → system.ping
(NEW)             → system.info
(NEW)             → system.diagnostics
geocode_query     → system.geocode ❌ 修复 stub
geocode_search    → system.geocode (合并)
```

---

## 2. 功能-接口总对应表

### 2.1 文件管理 (`files.`)

| # | 接口 | GUI 功能 | 来源组件 | 旧命令 | 类型 |
|---|------|---------|---------|--------|------|
| F1 | `files.list` | Filmstrip 文件列表、StatusBar 文件计数 | Filmstrip, StatusBar | `list_files` ✅ | 保留升级 |
| F2 | `files.add` | Import 按钮、OS 拖入 | FilmstripToolbar | `add_files` ✅ | 保留升级 |
| F3 | `files.remove` | Clear 按钮、右键删除 | FilmstripToolbar | `remove_files` ✅ | 保留升级 |
| F4 | `files.read` | Preview 加载原始图像 | PreviewCanvas | `read_file` ✅ | 保留升级 |
| F5 | `files.metadata` | Info 面板 EXIF/路径/尺寸/标签 | LibraryInfoPane | — | **新增** |
| F6 | `files.histogram` | Info 面板 RGB 直方图 | LibraryInfoPane | — | **新增** |
| F7 | `files.thumbnails` | ImageCard 缩略图、Gallery 网格 | Filmstrip, Library | `read_thumbnails` ✅ | 保留升级 |
| F8 | `files.set_rating` | ImageCard 评星、Info 评级 | ImageCard, InfoPane | — | **新增** |
| F9 | `files.set_tags` | 标签编辑、颜色标签 | ImageCard, InfoPane | — | **新增** |
| F10 | `files.open_dialog` | Import 原生文件对话框 | FilmstripToolbar | — | **新增** |

### 2.2 算子/插件 (`operators.`)

| # | 接口 | GUI 功能 | 来源组件 | 旧命令 | 类型 |
|---|------|---------|---------|--------|------|
| O1 | `operators.list` | PluginBrowser 插件列表/计数/图标/名称/类别 | PluginBrowser | — | **新增** |
| O2 | `operators.categories` | PluginBrowser 类别过滤色标、DagNode 色点 | PluginBrowser | — | **新增** |
| O3 | `operators.schema` | ParameterPanel 14 种 Widget 渲染、端口定义 | ParameterPanel | — | **新增** |

### 2.3 DAG 管线 (`pipeline.`)

| # | 接口 | GUI 功能 | 来源组件 | 旧命令 | 类型 |
|---|------|---------|---------|--------|------|
| P1 | `pipeline.get_graph` | DAG 加载/恢复/撤回恢复 | DAG Editor | — | **新增** |
| P2 | `pipeline.set_graph` | DAG 保存同步 | DAG Editor | — | **新增** |
| P3 | `pipeline.save` | Ctrl+S 命名保存 | DAG Editor | — | **新增** |
| P4 | `pipeline.load` | 加载已保存管线 | DAG Editor | — | **新增** |
| P5 | `pipeline.add_node` | 拖入插件创建节点 | DAG Canvas | — | **新增** |
| P6 | `pipeline.remove_node` | Delete/右键删除 | DAG Canvas | — | **新增** |
| P7 | `pipeline.connect_nodes` | 端口拖拽连线 | DAG Canvas | — | **新增** |
| P8 | `pipeline.disconnect_nodes` | 右键删除连线 | DAG Canvas | — | **新增** |
| P9 | `pipeline.rename_node` | 右键 Rename | ContextMenu | — | **新增** |
| P10 | `pipeline.copy_node` | 右键 Copy | ContextMenu | — | **新增** |
| P11 | `pipeline.duplicate_node` | 右键 Duplicate | ContextMenu | — | **新增** |
| P12 | `pipeline.toggle_node` | 右键 Disable/Enable | ContextMenu | — | **新增** |
| P13 | `pipeline.set_params` | ParameterPanel 参数编辑 | ParameterPanel | `set_dag_param` ⚠️ | **修复 no-op** |
| P14 | `pipeline.get_params` | 参数值加载回显 | ParameterPanel | — | **新增** |
| P15 | `pipeline.execute` | 管线执行→预览更新 | Preview | — | **新增** |
| P16 | `pipeline.validate` | ✓ Validate 按钮 | PipelineToolbar | — | **新增** |
| P17 | `pipeline.status` | 节点状态点(绿/蓝/红) | PipelineStatus | `get_dag_state` ❌ | **修复 stub** |
| P18 | `pipeline.logs` | 错误日志查询 | DebugPanel | `get_error_log` ❌ | **修复 stub** |

### 2.4 文件分组 (`groups.`)

| # | 接口 | GUI 功能 | 来源组件 | 旧命令 | 类型 |
|---|------|---------|---------|--------|------|
| G1 | `groups.list` | GroupChips 列表+计数 | GroupChips | `list_groups` ✅ | 保留升级 |
| G2 | `groups.create` | [+] 新建分组 | GroupChips | `create_group` ✅ | 保留升级 |
| G3 | `groups.remove` | 删除分组 | GroupChips | `delete_group` ✅ | 保留升级 |
| G4 | `groups.rename` | 重命名分组 | GroupChips | — | **新增** |
| G5 | `groups.add_files` | 文件拖入分组 | GroupChips | `add_to_group` ❌ | **修复 stub** |
| G6 | `groups.remove_files` | 从分组移除文件 | GroupChips | — | **新增** |
| G7 | `groups.set_color` | 分组色点 5×5px | GroupChips | — | **新增** |

### 2.5 管线预设 (`presets.`)

| # | 接口 | GUI 功能 | 来源组件 | 旧命令 | 类型 |
|---|------|---------|---------|--------|------|
| R1 | `presets.list` | Batch Preset 下拉选择 | BatchParams | `list_presets` ✅ | 保留升级 |
| R2 | `presets.get` | 加载预设详情 | BatchParams | `get_preset` ✅ | 保留升级 |
| R3 | `presets.save` | 保存当前管线为预设 | BatchParams | `save_preset` ✅ | 保留升级 |

### 2.6 批处理 (`batch.`)

| # | 接口 | GUI 功能 | 来源组件 | 旧命令 | 类型 |
|---|------|---------|---------|--------|------|
| B1 | `batch.start` | ▶ Start 按钮 | BatchControls | `run_batch` ✅ | 保留升级 |
| B2 | `batch.cancel` | ■ Stop 按钮 | BatchControls | `run_batch_cancel` ✅ | 保留升级 |
| B3 | `batch.pause` | ⏸ Pause 按钮 | BatchControls | — | **新增** |
| B4 | `batch.resume` | ▶ Resume (暂停后) | BatchControls | — | **新增** |
| B5 | `batch.status` | 队列/进度/计时/ETA/阶段 | BatchQueue, BatchProgress | `get_batch_state` ❌ | **修复 stub** |
| B6 | `batch.retry` | 失败项 Retry 按钮 | QueueItem | — | **新增** |

### 2.7 图像预览 (`preview.`)

| # | 接口 | GUI 功能 | 来源组件 | 旧命令 | 类型 |
|---|------|---------|---------|--------|------|
| V1 | `preview.request` | 参数变化→触发渲染 | PreviewCanvas | — | **新增** |
| V2 | `preview.status` | 加载中/计算中动画 | PreviewCanvas | — | **新增** |
| V3 | `preview.cancel` | 切换图像取消旧渲染 | PreviewCanvas | — | **新增** |

### 2.8 应用设置 (`settings.`)

| # | 接口 | GUI 功能 | 来源组件 | 旧命令 | 类型 |
|---|------|---------|---------|--------|------|
| S1 | `settings.get` | 全部 4 个 Tab 加载 (20+ 个字段) | SettingsDialog | `get_settings` ✅ | 保留升级 |
| S2 | `settings.set` | Save 按钮 | SettingsDialog | `set_settings` ✅ | 保留升级 |

### 2.9 系统状态 (`system.`)

| # | 接口 | GUI 功能 | 来源组件 | 旧命令 | 类型 |
|---|------|---------|---------|--------|------|
| Y1 | `system.ping` | TitleBar 连接指示器、StatusBar 状态 | TitleBar, StatusBar | — | **新增** |
| Y2 | `system.info` | StatusBar RAM 使用 | StatusBar | — | **新增** |
| Y3 | `system.diagnostics` | F1 调试面板(日志/缓存/任务/DAG) | DebugPanel | — | **新增** |
| Y4 | `system.geocode` | GPS 地理编码 (高级设置→地图) | Settings→Advanced | `geocode_*` ❌ | **修复 stub** |

---

## 3. 接口详细设计

### 3.1 `files.` — 文件管理

---

#### `files.list` — 列出文件库所有文件

| 属性 | 值 |
|------|-----|
| **用途** | Filmstrip 列表、StatusBar 文件计数、Library Gallery |
| **旧命令** | `list_files` ✅ 已实现 |
| **方向** | invoke (前端 → 后端) |
| **参数** | 无 |
| **返回** | `Vec<FileEntry>` |

```rust
/// 文件条目
pub struct FileEntry {
    pub id: Uuid,
    pub path: PathBuf,
    pub size: u64,           // 字节
    pub mtime: i64,          // Unix 时间戳
    pub image_info: Option<ImageInfo>,

    // 新增字段
    pub rating: Option<i8>,         // 1-5 星
    pub tags: Vec<String>,          // 用户标签
    pub has_override: bool,         // 是否有覆盖参数
}

pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
    pub format: String,       // "ARW", "DNG", "JPEG"
    pub bit_depth: u8,
    pub color_space: String,  // "sRGB", "AdobeRGB"
}
```

| 错误 | 说明 |
|------|------|
| — | 空列表返回 `[]` 而不是错误 |

---

#### `files.add` — 添加文件到库

| 属性 | 值 |
|------|-----|
| **用途** | Import 按钮选择文件后、OS 拖放 |
| **旧命令** | `add_files` ✅ 已实现 |
| **方向** | invoke |
| **参数** | `paths: Vec<String>` |
| **返回** | `Vec<FileEntry>` (新创建的条目) |

```rust
pub struct FilesAddRequest { pub paths: Vec<String>; }
pub type FilesAddResponse = Vec<FileEntry>;
```

| 错误 | 说明 |
|------|------|
| `file_not_found` | 路径不存在 |
| `unsupported_format` | 格式不受支持 |
| `duplicate` | 文件已在库中 |

---

#### `files.remove` — 从库移除文件

| 属性 | 值 |
|------|-----|
| **用途** | Clear 按钮、右键删除 |
| **旧命令** | `remove_files` ✅ 已实现 |
| **方向** | invoke |
| **参数** | `file_ids: Vec<Uuid>` |
| **返回** | `()` |

| 错误 | 说明 |
|------|------|
| `file_not_found` | 文件 ID 不存在 |

---

#### `files.read` — 读取图像数据+元数据

| 属性 | 值 |
|------|-----|
| **用途** | Preview Canvas 加载图像 |
| **旧命令** | `read_file` ✅ 已实现 |
| **方向** | invoke |
| **参数** | `file_id: Uuid` |
| **返回** | `(SharedImage, MetaDataBag)` — 通过 serde 序列化传 base64/引用 |

| 错误 | 说明 |
|------|------|
| `file_not_found` | — |
| `decode_error` | 解码失败 |
| `io_error` | IO 错误 |

---

#### `files.thumbnails` — 批量读取缩略图

| 属性 | 值 |
|------|-----|
| **用途** | ImageCard 缩略图、Gallery 网格图 |
| **旧命令** | `read_thumbnails` ✅ 已实现 |
| **方向** | invoke |
| **参数** | `file_ids: Vec<Uuid>`, `size: ThumbnailSize` |
| **返回** | `Vec<SharedImage>` |

```rust
pub enum ThumbnailSize { Tiny, Small, Medium, Large }
// Tiny=16px, Small=64px, Medium=256px, Large=1024px
```

| 错误 | 说明 |
|------|------|
| `file_not_found` | — |
| `generate_error` | 生成失败 |

---

#### `files.metadata` 🔴 新增 — 获取完整元数据

| 属性 | 值 |
|------|-----|
| **用途** | Library Info 面板 EXIF/路径/尺寸、Preview 顶部栏 EXIF |
| **方向** | invoke |
| **参数** | `file_id: Uuid` |
| **返回** | `FileMetadata` |

```rust
pub struct FileMetadata {
    pub file_id: Uuid,
    pub path: PathBuf,
    pub size: u64,
    pub mtime: i64,
    pub image_info: ImageInfo,
    pub exif: ExifSummary,         // 相机/镜头/光圈/快门/ISO/日期
    pub rating: Option<i8>,        // 1-5 星
    pub color_label: Option<String>,
    pub tags: Vec<String>,
    pub gps: Option<GpsCoord>,
    pub histogram: Option<HistogramData>, // 可选，小尺寸直方图
}

pub struct ExifSummary {
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub lens: Option<String>,
    pub focal_length: Option<String>,   // "50mm"
    pub aperture: Option<String>,       // "ƒ/2.8"
    pub shutter_speed: Option<String>,  // "1/125s"
    pub iso: Option<u32>,
    pub date_taken: Option<i64>,
}

pub struct GpsCoord { pub latitude: f64; pub longitude: f64; pub altitude: Option<f64>; }
```

| 错误 | 说明 |
|------|------|
| `file_not_found` | — |
| `metadata_error` | 元数据解析失败 |

---

#### `files.histogram` 🔴 新增 — 获取 RGB 直方图

| 属性 | 值 |
|------|-----|
| **用途** | Library Info 面板直方图(≈60px 高) |
| **方向** | invoke |
| **参数** | `file_id: Uuid`, `bins: Option<u32>` (默认 256) |
| **返回** | `HistogramData` |

```rust
pub struct HistogramData {
    pub r: Vec<u32>;       // 红色通道
    pub g: Vec<u32>;       // 绿色
    pub b: Vec<u32>;       // 蓝色
    pub luminance: Vec<u32>;  // 亮度
    pub bins: u32;
}
```

---

#### `files.set_rating` 🔴 新增 — 设置文件评级

| 属性 | 值 |
|------|-----|
| **用途** | ImageCard 悬停评星、Info 面板评级 + 颜色标签 |
| **方向** | invoke |
| **参数** | `file_id: Uuid`, `rating: Option<i8>`, `color_label: Option<String>` |

```rust
pub struct SetRatingRequest {
    pub file_id: Uuid,
    pub rating: Option<i8>,         // 1-5, None=清除
    pub color_label: Option<String>, // "red"/"yellow"/"green"/"blue"/"purple"
}
```

| 错误 | 说明 |
|------|------|
| `file_not_found` | — |
| `invalid_rating` | rating 不在 1-5 范围 |

---

#### `files.set_tags` 🔴 新增 — 设置文件标签

| 属性 | 值 |
|------|-----|
| **用途** | ImageCard 角标标签编辑 |
| **方向** | invoke |
| **参数** | `file_id: Uuid`, `tags: Vec<String>` (替换全部) |
| **返回** | `()` |

---

#### `files.open_dialog` 🔴 新增 — 系统文件选择对话框

| 属性 | 值 |
|------|-----|
| **用途** | Import 按钮→选择图片文件 |
| **方向** | invoke (代理到 Tauri plugin-dialog) |
| **参数** | `filters: Option<Vec<FileFilter>>`, `multiple: bool` |
| **返回** | `Vec<String>` (选中文件路径) |

```rust
pub struct FileFilter { pub name: String; pub extensions: Vec<String>; }
```

> 实现上代理到 `@tauri-apps/plugin-dialog`，返回值传给 `files.add`。

---

### 3.2 `operators.` — 算子/插件

所有 `operators.*` 接口数据源为 `OpRegistry`，14 个算子逐一注册。

---

#### `operators.list` 🔴 新增 — 获取算子列表

| 属性 | 值 |
|------|-----|
| **用途** | PluginBrowser 插件列表、每项图标/名称/类别/色标 |
| **方向** | invoke |
| **参数** | 无 |
| **返回** | `Vec<OperatorDescriptor>` |

```rust
pub struct OperatorDescriptor {
    pub id: String,            // "builtin:exposure"
    pub display_name: String,  // "Exposure"
    pub description: String,   // "Adjust overall brightness"
    pub category: String,      // "Filter"
    pub icon: String,          // "📷" emoji
    pub color: String,         // "#ef4444"
    pub tags: Vec<String>,     // ["basic", "tone"]
    pub version: String,
    pub is_builtin: bool,
}
```

---

#### `operators.categories` 🔴 新增 — 获取分类列表

| 属性 | 值 |
|------|-----|
| **用途** | 类别过滤标签色标、DagNode 图标点颜色 |
| **方向** | invoke |
| **参数** | 无 |
| **返回** | `Vec<OpCategoryDef>` |

```rust
pub struct OpCategoryDef {
    pub id: String;       // "filter"
    pub name: String;     // "Filter"
    pub color: String;    // "#a855f7"
    pub count: usize;     // 该类算子数
}
```

**7 个分类及色标**:

| 类别 | 色标 | 数量 |
|------|------|:----:|
| Input | `#ef4444` | 1 |
| Transform | `#06b6d4` | 1 |
| Color | `#8b5cf6` | 2 |
| Correct | `#6366f1` | 1 |
| Enhance | `#a855f7` | 1 |
| Metadata | `#3b82f6` | 3 |
| Export | `#14b8a6` | 5 |

---

#### `operators.schema` 🔴 新增 — 获取算子 JSON Schema

| 属性 | 值 |
|------|-----|
| **用途** | ParameterPanel 全部参数控件渲染、端口定义、描述 |
| **方向** | invoke |
| **参数** | `op_id: String` |
| **返回** | `OperatorSchema` |

```rust
pub struct OperatorSchema {
    pub op_id: String,
    pub display_name: String,
    pub description: String,
    pub icon: String,
    pub color: String,
    pub tags: Vec<String>,

    /// 输入端口定义
    pub inputs: Vec<PortDef>,
    /// 输出端口定义
    pub outputs: Vec<PortDef>,

    /// 参数定义 (驱动 14 种 Widget 渲染)
    pub parameters: Vec<ParamDef>,

    /// 参数分组
    pub groups: Vec<ParamGroupDef>,
}

pub struct PortDef {
    pub id: String,
    pub name: String,
    pub data_type: String,   // "image" | "mask" | "metadata"
    pub required: bool,
}

pub struct ParamDef {
    pub key: String,           // "ev"
    pub label: String,         // "Exposure"
    pub description: Option<String>,
    pub widget: WidgetKind,    // 驱动前端控件选择
    pub default: serde_json::Value,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub unit: Option<String>,  // "EV" / "px" / "K"
    pub enum_values: Option<Vec<String>>,
    pub enum_labels: Option<Vec<String>>,
    pub group: String,         // "Basic" / "Advanced"
}

pub struct ParamGroupDef {
    pub name: String,
    pub collapsed: bool,
}

pub enum WidgetKind {
    Slider,    // ← Exposure.ev, Levels.gamma
    Number,    // ← Crop.x, Levels.black_point
    Enum,      // ← Output.format, ColorSpace.from
    Bool,      // ← Crop.flip_h, Crop.flip_v
    Color,     // ← (未来色彩参数)
    Curve,     // ← ToneCurve.curve_r/g/b
    Path,      // ← Input.source, Output.destination
}
```

| 错误 | 说明 |
|------|------|
| `operator_not_found` | 算子 ID 不存在 |

---

### 3.3 `pipeline.` — DAG 管线

**状态管理策略**: 前端为主 + 后端同步
- 实时编辑（拖拽节点、临时连线）→ ReactFlow 前端处理
- 关键操作（保存、加载、执行、验证）→ 同步后端
- 撤销/重做 → zundo 前端 50 步历史，后端不做 undo stack

---

#### `pipeline.get_graph` 🔴 新增 — 获取 DAG 图

| 属性 | 值 |
|------|-----|
| **用途** | 初始加载 DAG、恢复会话 |
| **方向** | invoke |
| **参数** | `pipeline_id: Option<Uuid>` (None=当前活跃) |
| **返回** | `PipelineGraph` |

```rust
pub struct PipelineGraph {
    pub nodes: Vec<PipelineNode>,
    pub edges: Vec<PipelineEdge>,
    pub metadata: GraphMetadata,
}

pub struct PipelineNode {
    pub id: Uuid,
    pub op_id: String,            // "builtin:exposure"
    pub label: Option<String>,
    pub position: Position,       // { x: f64, y: f64 }
    pub enabled: bool,
    pub params: HashMap<String, serde_json::Value>,
    pub state: NodeState,         // idle | computing | done | error
}

pub struct PipelineEdge {
    pub id: Uuid,
    pub source_node: Uuid,
    pub source_port: String,
    pub target_node: Uuid,
    pub target_port: String,
}

pub struct Position { pub x: f64; pub y: f64; }
pub enum NodeState { Idle, Computing, Done, Error(String) }

pub struct GraphMetadata {
    pub name: Option<String>,
    pub created_at: i64,
    pub modified_at: i64,
    pub version: u32,
}
```

---

#### `pipeline.set_graph` 🔴 新增 — 设置 DAG 图

| 属性 | 值 |
|------|-----|
| **用途** | Ctrl+S 保存、自动保存 |
| **方向** | invoke |
| **参数** | `graph: PipelineGraph` |
| **返回** | `Uuid` (pipeline_id) |

---

#### `pipeline.save` 🔴 新增 — 命名保存管线

| 属性 | 值 |
|------|-----|
| **用途** | "Save Pipeline As" 命令 |
| **方向** | invoke |
| **参数** | `name: String`, `description: Option<String>`, `graph: PipelineGraph` |
| **返回** | `Uuid` (preset_id) |

> 与 `presets.save` 关系: `pipeline.save` 创建命名预设，`presets.save` 更新已有预设。

---

#### `pipeline.load` 🔴 新增 — 加载管线

| 属性 | 值 |
|------|-----|
| **用途** | 打开已保存管线 |
| **方向** | invoke |
| **参数** | `preset_id: Uuid` |
| **返回** | `PipelineGraph` |

---

#### `pipeline.add_node` 🔴 新增 — 添加节点

| 属性 | 值 |
|------|-----|
| **用途** | 从 PluginBrowser 拖入创建节点 |
| **方向** | invoke |
| **参数** | `op_id: String`, `position: Position` |
| **返回** | `PipelineNode` (含生成的 node_id) |

| 错误 | 说明 |
|------|------|
| `operator_not_found` | op_id 不存在 |

---

#### `pipeline.remove_node` 🔴 新增 — 删除节点

| 属性 | 值 |
|------|-----|
| **用途** | Delete/Backspace 键、右键 Delete |
| **方向** | invoke |
| **参数** | `node_id: Uuid` |
| **返回** | `()` |

---

#### `pipeline.connect_nodes` 🔴 新增 — 连接节点

| 属性 | 值 |
|------|-----|
| **用途** | 端口拖拽连线 |
| **方向** | invoke |
| **参数** | `source_node: Uuid`, `source_port: String`, `target_node: Uuid`, `target_port: String` |
| **返回** | `Uuid` (edge_id) |

| 错误 | 说明 |
|------|------|
| `incompatible_ports` | 端口类型不兼容 |
| `would_create_cycle` | 导致循环依赖 |
| `port_not_found` | 端口无效 |

---

#### `pipeline.disconnect_nodes` 🔴 新增 — 断开连接

| 属性 | 值 |
|------|-----|
| **用途** | 右键 Delete 连线 |
| **方向** | invoke |
| **参数** | `edge_id: Uuid` |
| **返回** | `()` |

---

#### `pipeline.rename_node` 🔴 新增 — 重命名节点

| 属性 | 值 |
|------|-----|
| **用途** | 右键 Rename |
| **方向** | invoke |
| **参数** | `node_id: Uuid`, `label: String` |
| **返回** | `()` |

---

#### `pipeline.copy_node` / `pipeline.duplicate_node` 🔴 新增 — 复制节点

| 属性 | `copy_node` | `duplicate_node` |
|------|-------------|-------------------|
| **用途** | 右键 Copy | 右键 Duplicate |
| **参数** | `node_id: Uuid` | `node_id: Uuid`, `offset: Position` |
| **返回** | `PipelineNode` (序列化数据) | `PipelineNode` (新节点) |

---

#### `pipeline.toggle_node` 🔴 新增 — 启用/禁用节点

| 属性 | 值 |
|------|-----|
| **用途** | 右键 Disable/Enable、PluginHeader 开关 |
| **方向** | invoke |
| **参数** | `node_id: Uuid`, `enabled: bool` |
| **返回** | `()` |

---

#### `pipeline.set_params` ⚠️ 修复 — 设置参数触发重算

| 属性 | 值 |
|------|-----|
| **用途** | ParameterPanel 拖拽滑块→设置参数→触发预览 |
| **旧实现** | `set_dag_param` — **no-op** (commands.rs L242) |
| **修复方向** | 存储参数 + 标记脏节点 + 触发重算 |
| **方向** | invoke |
| **参数** | `node_id: Uuid`, `params: HashMap<String, Value>` |
| **返回** | `()` |

**实现要点**:
1. 更新后端 DAG 节点参数缓存
2. 标记节点及其下游为 dirty
3. 若前端请求，启动 `pipeline.execute` 异步重算

---

#### `pipeline.get_params` 🔴 新增 — 获取节点参数

| 属性 | 值 |
|------|-----|
| **用途** | ParameterPanel 值回显、选中节点时参数还原 |
| **方向** | invoke |
| **参数** | `node_id: Uuid` |
| **返回** | `HashMap<String, serde_json::Value>` |

| 错误 | 说明 |
|------|------|
| `node_not_found` | — |

---

#### `pipeline.execute` 🔴 新增 — 异步执行 DAG

| 属性 | 值 |
|------|-----|
| **用途** | 管线计算→预览更新 |
| **方向** | invoke |
| **参数** | 无 (执行当前 DAG 图) |
| **返回** | `Uuid` (execution_id) |

**数据流**:
```
1. 前端 invoke pipeline.execute()
2. 后端 topo sort → 并行执行节点
3. emit preview_updated { status: 'recomputing' }
4. emit preview_updated { status: 'ok', image_url }
5. 前端 Preview Canvas 刷新图像
```

| 错误 | 说明 |
|------|------|
| `graph_empty` | 无节点 |
| `graph_invalid` | 图不完整 |
| `node_execution_error` | 节点执行失败 |

---

#### `pipeline.validate` 🔴 新增 — 验证 DAG 完整性

| 属性 | 值 |
|------|-----|
| **用途** | ✓ Validate 按钮、右键 Validate |
| **方向** | invoke |
| **参数** | `node_id: Option<Uuid>` (None=全图) |
| **返回** | `ValidationResult` |

```rust
pub struct ValidationResult {
    pub valid: bool;
    pub issues: Vec<ValidationIssue>;
}

pub struct ValidationIssue {
    pub severity: IssueSeverity; // error | warning | info
    pub node_id: Option<Uuid>;
    pub message: String;
    pub code: String;
}
```

**验证规则**:
1. 所有必须端口已连接
2. 无循环依赖
3. 所有 op_id 有效
4. 输入节点存在 / 输出节点存在

---

#### `pipeline.status` ❌ 修复 — 获取 DAG 执行状态

| 属性 | 值 |
|------|-----|
| **用途** | 节点状态点(🟢/🔄/🔴)、PipelineStatus 文字 |
| **旧命令** | `get_dag_state` ❌ 返回 error |
| **方向** | invoke |
| **参数** | 无 |
| **返回** | `PipelineStatus` |

```rust
pub struct PipelineStatus {
    pub state: PipelineState;   // idle | computing | done | error
    pub node_states: HashMap<Uuid, NodeState>;
    pub progress: Option<f64>;
    pub execution_time_ms: Option<u64>;
    pub error_summary: Option<String>;
}
pub enum PipelineState { Idle, Computing, Done, Error }
```

---

#### `pipeline.logs` ❌ 修复 — 获取 DAG 错误日志

| 属性 | 值 |
|------|-----|
| **用途** | 错误日志面板 |
| **旧命令** | `get_error_log` ❌ 返回 error |
| **方向** | invoke |
| **参数** | `max_count: Option<u32>` |
| **返回** | `Vec<LogEntry>` |

```rust
pub struct LogEntry { pub timestamp: i64; pub level: String; pub node_id: Option<Uuid>; pub message: String; }
```

---

### 3.4 `groups.` — 文件分组

| 接口 | 用途 | 旧命令 | 参数 | 返回 |
|------|------|--------|------|------|
| `groups.list` | GroupChips 列表 | `list_groups` ✅ | 无 | `Vec<FileGroup>` |
| `groups.create` | [+] 新建分组 | `create_group` ✅ | name, file_ids, color | `Uuid` |
| `groups.remove` | 删除分组 | `delete_group` ✅ | group_id | `()` |
| `groups.rename` 🔴 | 重命名分组 | — | group_id, name | `()` |
| `groups.add_files` ❌ | 文件拖入分组 | `add_to_group` stub | group_id, file_ids | `()` |
| `groups.remove_files` 🔴 | 从分组移除 | — | group_id, file_ids | `()` |
| `groups.set_color` 🔴 | 分组色点 | — | group_id, color | `()` |

```rust
pub struct FileGroup {
    pub id: Uuid;
    pub name: String;
    pub color: Option<String>;    // "#10b981"
    pub file_ids: Vec<Uuid>;
    pub created_at: i64;
}
```

---

### 3.5 `presets.` — 管线预设

| 接口 | 用途 | 旧命令 | 参数 | 返回 |
|------|------|--------|------|------|
| `presets.list` | Batch Preset 下拉 | `list_presets` ✅ | 无 | `Vec<PresetSummary>` |
| `presets.get` | 加载预设详情 | `get_preset` ✅ | preset_id | `Preset` |
| `presets.save` | 保存预设 | `save_preset` ✅ | preset | `()` |

```rust
pub struct PresetSummary {
    pub id: Uuid;
    pub name: String;
    pub description: Option<String>;
    pub created_at: i64;
    pub modified_at: i64;
    pub node_count: u32;
}
```

---

### 3.6 `batch.` — 批处理

---

#### `batch.start` — 启动批处理

| 属性 | 值 |
|------|-----|
| **用途** | ▶ Start 按钮 |
| **旧命令** | `run_batch` ✅ |
| **方向** | invoke |
| **参数** | `preset_id: Uuid`, `file_ids: Vec<Uuid>`, `params: BatchParams` |
| **返回** | `Uuid` (batch_id) |

```rust
pub struct BatchStartRequest {
    pub preset_id: Uuid;
    pub file_ids: Vec<Uuid>;
    pub params: BatchParams;
}

pub struct BatchParams {
    pub concurrency: u32;      // 默认 4
    pub retry_count: u32;      // 默认 3
    pub retry_delay_sec: u32;  // 默认 5
    pub on_error: OnErrorMode; // Pause | Skip | Continue
    pub output_dir: Option<String>;
}

pub enum OnErrorMode { Pause, Skip, Continue }
```

---

#### `batch.cancel` — 停止批处理

| 属性 | 值 |
|------|-----|
| **用途** | ■ Stop 按钮 |
| **旧命令** | `run_batch_cancel` ✅ |
| **方向** | invoke |
| **参数** | `batch_id: Option<Uuid>` |
| **返回** | `()` |

---

#### `batch.pause` 🔴 新增 — 暂停批处理

| 属性 | 值 |
|------|-----|
| **用途** | ⏸ Pause 按钮 |
| **方向** | invoke |
| **参数** | `batch_id: Option<Uuid>` |
| **返回** | `()` |

> 暂停时当前文件完成后即停，已处理结果保留。

---

#### `batch.resume` 🔴 新增 — 恢复批处理

| 属性 | 值 |
|------|-----|
| **用途** | ▶ Resume (暂停后) |
| **方向** | invoke |
| **参数** | `batch_id: Option<Uuid>` |
| **返回** | `()` |

---

#### `batch.status` ❌ 修复 — 完整批处理状态

| 属性 | 值 |
|------|-----|
| **用途** | 队列列表、进度恢复、计时、ETA、分阶段进度 |
| **旧命令** | `get_batch_state` ❌ 返回 error |
| **方向** | invoke |
| **参数** | `batch_id: Option<Uuid>` |
| **返回** | `BatchFullStatus` |

```rust
pub struct BatchFullStatus {
    pub batch_id: Uuid;
    pub state: BatchState;      // idle | running | paused | completed | cancelled | error
    pub items: Vec<BatchItemStatus>;
    pub total: u32;
    pub done: u32;
    pub success: u32;
    pub failed: u32;
    pub started_at: Option<i64>;
    pub elapsed_sec: Option<u64>;
    pub eta_sec: Option<u64>;
    pub stages: Vec<StageProgress>;
}

pub struct BatchItemStatus {
    pub file_id: Uuid;
    pub file_name: String;
    pub status: ItemStatus;    // pending | processing | success | error
    pub progress: f32;
    pub error: Option<String>;
    pub duration_ms: Option<u64>;
}

pub enum ItemStatus { Pending, Processing, Success, Error }
pub enum BatchState { Idle, Running, Paused, Completed, Cancelled, Error }

pub struct StageProgress {
    pub name: String;
    pub state: StageState;     // pending | running | done | skipped
    pub progress: f32;
}

pub enum StageState { Pending, Running, Done, Skipped }
```

---

#### `batch.retry` 🔴 新增 — 重试失败项

| 属性 | 值 |
|------|-----|
| **用途** | 失败队列项 Retry 按钮 |
| **方向** | invoke |
| **参数** | `batch_id: Uuid`, `file_ids: Vec<Uuid>` |
| **返回** | `()` |

| 错误 | 说明 |
|------|------|
| `not_failed` | 文件不处于失败状态 |

---

### 3.7 `preview.` — 图像预览

---

#### `preview.request` 🔴 新增 — 请求预览渲染

| 属性 | 值 |
|------|-----|
| **用途** | 参数变化后刷新预览图像 |
| **方向** | invoke |
| **参数** | `file_id: Uuid`, `pipeline_id: Uuid` |
| **返回** | `Uuid` (render_id) |

**数据流**:
```
1. 前端: preview.request(file_id, pipeline_id)
2. 后端: 执行 DAG → 计算结果
3. 后端: emit preview_updated { status: 'recomputing' }
4. 后端: emit preview_updated { status: 'ok', image_id, image_url }
5. 前端: Preview Canvas 显示新图像
```

| 错误 | 说明 |
|------|------|
| `file_not_found` | — |
| `pipeline_not_found` | — |

---

#### `preview.status` 🔴 新增 — 查询预览状态

| 属性 | 值 |
|------|-----|
| **用途** | Preview 加载中/计算中动画 |
| **方向** | invoke |
| **参数** | `render_id: Uuid` |
| **返回** | `PreviewStatusResponse` |

```rust
pub struct PreviewStatusResponse {
    pub state: PreviewState;  // idle | rendering | done | error
    pub progress: Option<f32>;
    pub image_id: Option<Uuid>;
    pub error: Option<String>;
}

pub enum PreviewState { Idle, Rendering, Done, Error }
```

---

#### `preview.cancel` 🔴 新增 — 取消渲染

| 属性 | 值 |
|------|-----|
| **用途** | 切换图像/参数 → 取消旧渲染 |
| **方向** | invoke |
| **参数** | `render_id: Uuid` |
| **返回** | `()` |

---

### 3.8 `settings.` — 应用设置

| 接口 | 用途 | 旧命令 | 参数 | 返回 |
|------|------|--------|------|------|
| `settings.get` | 全部 4 Tab 加载 | `get_settings` ✅ | 无 | `Settings` (扩展后) |
| `settings.set` | Save 按钮 | `set_settings` ✅ | `value: Settings` | `()` |

---

### 3.9 `system.` — 系统状态

---

#### `system.ping` 🔴 新增 — 健康检测

| 属性 | 值 |
|------|-----|
| **用途** | TitleBar 连接指示器、StatusBar 后端状态 |
| **方向** | invoke |
| **参数** | 无 |
| **返回** | `PingResponse` |

```rust
pub struct PingResponse {
    pub status: String;     // "ok"
    pub version: String;    // "0.1.0"
    pub uptime_sec: u64;
}
```

> 前端每 5 秒调用。超时→判定断开。

---

#### `system.info` 🔴 新增 — 系统资源

| 属性 | 值 |
|------|-----|
| **用途** | StatusBar RAM 使用 |
| **方向** | invoke |
| **参数** | 无 |
| **返回** | `SystemInfo` |

```rust
pub struct SystemInfo {
    pub memory: MemoryInfo;
    pub cache: CacheInfo;
}

pub struct MemoryInfo {
    pub total_mb: u64;
    pub used_mb: u64;
    pub process_mb: u64;    // 本进程
}

pub struct CacheInfo {
    pub thumbnail_cache_mb: u64;
    pub thumbnail_cache_count: u32;
    pub preview_cache_mb: u64;
}
```

---

#### `system.diagnostics` 🔴 新增 — 诊断信息

| 属性 | 值 |
|------|-----|
| **用途** | F1 调试面板 |
| **方向** | invoke |
| **参数** | 无 |
| **返回** | `DiagnosticsInfo` |

```rust
pub struct DiagnosticsInfo {
    pub recent_logs: Vec<LogEntry>;
    pub cache_hit_ratio: f64;
    pub active_tasks: u32;
    pub dag_nodes: u32;
    pub dag_edges: u32;
    pub loaded_plugins: Vec<String>;
}
```

---

#### `system.geocode` ❌ 修复 — 地理编码

| 属性 | 值 |
|------|-----|
| **用途** | GPS 坐标↔地址转换 |
| **旧命令** | `geocode_query` + `geocode_search` 均 stub |
| **方向** | invoke |
| **参数** | `GeocodeRequest` |
| **返回** | `GeocodeResult` |

```rust
pub struct GeocodeRequest {
    pub mode: GeocodeMode;
    pub lat: Option<f64>;
    pub lon: Option<f64>;
    pub address: Option<String>;
}

pub enum GeocodeMode { ReverseGeocode, Geocode }

pub struct GeocodeResult {
    pub address: Option<String>;
    pub coordinates: Option<GpsCoord>;
}
```

---

## 4. 事件系统设计

### 统一事件通道

所有后端→前端事件通过单一通道 `app_event` 下发，`kind` 字段区分。

```rust
// events.rs (升级版)
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AppEvent {
    BatchProgress(BatchProgressPayload),
    PreviewUpdated(PreviewUpdatedPayload),
    ThumbnailReady(ThumbnailReadyPayload),
    LogError(LogErrorPayload),
    StateChanged(StateChangedPayload),
    SettingsChanged,
}
```

### 事件 Payload 定义 (TypeScript)

```typescript
// 前端 types/events.ts

// BatchProgress (扩展版: 增加 stages + eta)
interface BatchProgressPayload {
  batch_id: string;
  state: 'running' | 'paused' | 'completed' | 'cancelled';
  done: number;
  total: number;
  success: number;
  failed: number;
  current_file: string | null;
  stages: { name: string; state: string; progress: number }[];
  elapsed_sec: number;
  eta_sec: number | null;
}

// PreviewUpdated (增加 image_url)
interface PreviewUpdatedPayload {
  node_id: string;
  image_id: string;
  status: 'recomputing' | 'ok' | 'error';
  image_url?: string;       // ← 新增 blob/data URL
}

// ThumbnailReady (不变)
interface ThumbnailReadyPayload {
  file_id: string;
  size: 'tiny' | 'small' | 'medium' | 'large';
  image_url: string;
}

// LogError (增加 severity)
interface LogErrorPayload {
  file_id?: string;
  error: string;
  severity: 'warning' | 'error' | 'fatal';  // ← 新增
  timestamp: number;
}

// StateChanged (不变)
interface StateChangedPayload {
  state_kind: 'batch' | 'library' | 'pipeline';
}

// SettingsChanged (无 payload)
type SettingsChangedPayload = void;
```

### 事件触发时机

| 事件 | 触发条件 | 发射源 |
|------|---------|--------|
| `batch_progress` | 每完成一个文件 / 暂停 / 完成 / 出错 | batch scheduler |
| `preview_updated` | DAG 执行完成 (pipeline.execute) / 每帧状态 | DAG executor |
| `thumbnail_ready` | 后台缩略图生成完成 | thumbnail generator |
| `log_error` | 任一处发生错误 | 全局 error handler |
| `state_changed` | 文件库/预设/管线持久化完成 | state persister |
| `settings_changed` | 设置保存完成 | settings setter |

---

## 5. 统一错误处理

### 错误格式

```rust
pub struct ApiError {
    pub code: String,                 // 机器可读
    pub message: String,              // 用户可读
    pub details: Option<serde_json::Value>,
}

pub type ApiResult<T> = Result<T, ApiError>;
```

### 错误码一览

| code | 域 | HTTP 类比 |
|------|----|:---------:|
| `file_not_found` | files | 404 |
| `decode_error` | files | 422 |
| `unsupported_format` | files | 415 |
| `metadata_error` | files | 422 |
| `invalid_rating` | files | 422 |
| `operator_not_found` | operators | 404 |
| `node_not_found` | pipeline | 404 |
| `graph_empty` | pipeline | 422 |
| `graph_invalid` | pipeline | 422 |
| `incompatible_ports` | pipeline | 422 |
| `would_create_cycle` | pipeline | 422 |
| `preset_not_found` | presets | 404 |
| `batch_not_found` | batch | 404 |
| `batch_already_running` | batch | 409 |
| `no_files` | batch | 422 |
| `not_failed` | batch | 422 |
| `render_not_found` | preview | 404 |
| `internal_error` | 通用 | 500 |
| `not_implemented` | 通用 | 501 |

---

## 6. Settings 结构扩展

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    // === 已有 (保留) ===
    pub gps_provider: GpsProvider,
    pub gps_api_keys: HashMap<GpsProvider, String>,
    pub smart_debounce_ms: u64,
    pub thumbnail_cache_mb: u64,
    pub raw_engine: RawEngine,
    pub default_output_format: String,
    pub default_output_dir: Option<PathBuf>,
    pub default_jxl_effort: i64,
    pub default_jxl_distance: f64,
    pub default_avif_quality: i64,
    pub default_heif_quality: i64,

    // === 新增 ===
    pub theme: String,                  // "dark" | "light" | "system"
    pub language: String,               // "en" | "zh" | "ja"
    pub preview_cache_mb: u64,          // 默认 2048
    pub auto_clear_cache: bool,         // 默认 false
    pub worker_threads: u32,            // 默认 4
    pub gpu_acceleration: bool,         // 默认 false
    pub default_jpeg_quality: i64,      // 默认 95, 0-100
    pub plugin_directory: Option<String>,
    pub log_level: String,              // "debug" | "info" | "warn" | "error"
    pub max_log_size_mb: u64,           // 默认 50
}
```

---

## 7. 迁移计划

### 阶段一：框架搭建 (~2h)

| 步骤 | 工时 |
|------|:----:|
| 1. 创建 `ApiError` + `ApiResult<T>` 统一错误 | 0.5h |
| 2. 建立 v2 模块结构 (9 域) | 1h |
| 3. 实现 `system.ping` (验证通道) | 0.5h |

### 阶段二：文件管理群 (~8h)

| 步骤 | 工时 |
|------|:----:|
| 4. `files.list/add/remove/read` 改签名为 v2 | 1h |
| 5. `files.thumbnails` 改签名为 v2 | 0.5h |
| 6. `files.metadata` + `files.histogram` 新增 | 2h |
| 7. `files.set_rating` + `files.set_tags` 新增 | 1h |
| 8. `files.open_dialog` 新增 (Tauri plugin) | 1h |
| 9. 连接前端 Filmstrip 按钮到新 API | 2.5h |

### 阶段三：算子注册 (~9h)

| 步骤 | 工时 |
|------|:----:|
| 10. `operators.list` — 从 OpRegistry 读 14 个算子 | 1h |
| 11. `operators.categories` — 7 个分类色标 | 0.5h |
| 12. `operators.schema` — parameters() → JSON Schema | 2h |
| 13. 扩展 Rust ImageOp: 完善现有 10 个 + 新增 4 个骨架 | 4h |
| 14. 连接 PluginBrowser → operators.list | 1h |
| 15. 替换 MOCK_SCHEMAS → operators.schema | 0.5h |

### 阶段四：DAG 管线 (~20h)

| 步骤 | 工时 |
|------|:----:|
| 16. `pipeline.save/load` — DAG 持久化 | 2h |
| 17. `pipeline.add_node/remove_node` | 2h |
| 18. `pipeline.connect/disconnect_nodes` | 2h |
| 19. `pipeline.rename/toggle/copy/duplicate_node` | 1h |
| 20. **修复** `pipeline.set_params` — 参数存储+脏标记+触发 | 3h |
| 21. `pipeline.get_params` | 0.5h |
| 22. `pipeline.execute` — 异步执行+事件 | 4h |
| 23. `pipeline.validate` — 完整性验证 | 2h |
| 24. **修复** `pipeline.status` + `pipeline.logs` | 1h |
| 25. 连接前端 DAG Editor + PipelineToolbar | 2.5h |

### 阶段五：分组+预设+批处理 (~12h)

| 步骤 | 工时 |
|------|:----:|
| 26. `groups.list/create/remove/rename/set_color` | 1h |
| 27. **修复** `groups.add_files` + 新增 `remove_files` | 1h |
| 28. `presets.list/get/save` 平移 | 0.5h |
| 29. `batch.start/cancel` 平移 | 1h |
| 30. **新增** `batch.pause/resume` | 2h |
| 31. **修复** `batch.status` | 2h |
| 32. **新增** `batch.retry` | 1h |
| 33. 扩展 `batch_progress` 事件 payload | 1h |
| 34. 连接前端 Batch UI | 2.5h |

### 阶段六：预览+设置+系统 (~8h)

| 步骤 | 工时 |
|------|:----:|
| 35. `preview.request/status/cancel` | 3h |
| 36. 扩展 Settings 结构 + 迁移 | 1h |
| 37. `system.info` — 系统资源 | 1h |
| 38. `system.diagnostics` — 调试面板 | 1h |
| 39. **修复** `system.geocode` | 2h |

### 阶段七：联调收尾 (~7h)

| 步骤 | 工时 |
|------|:----:|
| 40. 全面连接前端 7 个 Store 到新 API | 3h |
| 41. 移除旧 22 个命令 | 1h |
| 42. 前端 Hook 适配新命名 | 1h |
| 43. E2E 测试 | 2h |

### 总工时预估: ~66 小时 (≈8 人天)

---

## 附录 A: 新旧命令映射速查表

```rust
// main.rs — v2 全部命令注册
tauri::generate_handler![
    // files. (10)
    files_list, files_add, files_remove, files_read,
    files_thumbnails, files_metadata, files_histogram,
    files_set_rating, files_set_tags, files_open_dialog,

    // operators. (3)
    operators_list, operators_categories, operators_schema,

    // pipeline. (18)
    pipeline_get_graph, pipeline_set_graph, pipeline_save, pipeline_load,
    pipeline_add_node, pipeline_remove_node, pipeline_connect_nodes, pipeline_disconnect_nodes,
    pipeline_rename_node, pipeline_copy_node, pipeline_duplicate_node, pipeline_toggle_node,
    pipeline_set_params, pipeline_get_params,
    pipeline_execute, pipeline_validate,
    pipeline_status, pipeline_logs,

    // groups. (7)
    groups_list, groups_create, groups_remove, groups_rename,
    groups_add_files, groups_remove_files, groups_set_color,

    // presets. (3)
    presets_list, presets_get, presets_save,

    // batch. (6)
    batch_start, batch_cancel, batch_pause, batch_resume,
    batch_status, batch_retry,

    // preview. (3)
    preview_request, preview_status, preview_cancel,

    // settings. (2)
    settings_get, settings_set,

    // system. (4)
    system_ping, system_info, system_diagnostics, system_geocode,
]

// 总计: 10 + 3 + 18 + 7 + 3 + 6 + 3 + 2 + 4 = 56 个命令
// plus 6 种事件在单通道 app_event 上
```

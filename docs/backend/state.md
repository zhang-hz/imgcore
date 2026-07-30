# imgcore-state：设置、文件库与会话持久化

## 概述

`imgcore-state` 是 PhotoPipeline 的全局状态管理层，负责三个方面的持久化：**应用设置**（用户偏好、窗口布局、硬件配置）、**文件库**（导入照片的索引和元数据缓存）、**会话**（编辑状态、DAG 图结构、未保存的修改）。作为整个应用的状态中枢，`imgcore-state` 被所有其他模块依赖，提供统一的配置查询和状态访问接口。

在 PhotoPipeline 的架构中，状态管理是一个横切关注点。良好的状态管理设计能够保证应用重启后恢复工作现场、在多窗口模式下正确同步状态、以及支持未来的协作编辑功能。

## 整体架构

```mermaid
flowchart TD
    subgraph "imgcore-state"
        CFG[AppConfig<br/>应用设置]
        FL[FileLibrary<br/>文件库]
        SESSION[SessionManager<br/>会话管理]
    end

    subgraph "存储层"
        FS[文件系统<br/>JSON / SQLite]
        CACHE[内存缓存]
    end

    subgraph "消费者"
        TUI[imgcore-tui<br/>终端界面]
        DAG[imgcore-dag<br/>DAG 引擎]
        IO[imgcore-io<br/>文件操作]
        PLUGIN[imgcore-plugin<br/>插件系统]
    end

    CFG --> FS
    FL --> FS
    FL --> CACHE
    SESSION --> FS
    SESSION --> CACHE

    TUI -->|查询/设置| CFG
    TUI -->|浏览| FL
    DAG -->|加载/保存| SESSION
    IO -->|导入新的| FL
    PLUGIN -->|读取配置| CFG
```

## AppConfig：应用设置

### 配置层级

配置按优先级分为三层：

```rust
pub struct AppConfig {
    /// 用户显式修改的设置（最高优先级）
    user_overrides: RwLock<HashMap<ConfigKey, ConfigValue>>,

    /// 自动检测的硬件/环境配置（中等优先级）
    detected_config: DetectedConfig,

    /// 默认设置（最低优先级）
    defaults: ConfigDefaults,
}

pub struct ConfigDefaults {
    // 在代码中定义，作为硬编码的默认值
}
```

`ConfigKey` 使用点分隔的路径（如 `"ui.theme.mode"`）实现分层配置结构。

### 配置域

配置按功能域分组：

```rust
pub struct ConfigDefaults {
    // ─── 通用设置 ───
    pub general: GeneralConfig,
    pub language: String,

    // ─── 用户界面 ───
    pub ui: UiConfig,

    // ─── 图像处理 ───
    pub processing: ProcessingConfig,

    // ─── 色彩管理 ───
    pub color_management: ColorManagementConfig,

    // ─── 文件管理 ───
    pub file_management: FileManagementConfig,

    // ─── 性能 ───
    pub performance: PerformanceConfig,

    // ─── 插件 ───
    pub plugins: PluginConfig,
}

pub struct ProcessingConfig {
    /// 默认工作色彩空间
    pub working_color_space: ColorSpace,
    /// 默认渲染意图
    pub rendering_intent: RenderingIntent,
    /// 默认输出位深度
    pub output_bit_depth: u8,
    /// 默认输出格式
    pub output_format: ImageFormat,
    /// 默认 JPEG 质量
    pub jpeg_quality: u8,
}

pub struct PerformanceConfig {
    /// 使用的最大线程数（0 = 自动）
    pub max_threads: usize,
    /// 内存预算（MB，0 = 自动检测）
    pub memory_budget_mb: u64,
    /// 缩略图缓存大小（MB）
    pub thumbnail_cache_size_mb: u64,
    /// 是否启用 GPU 加速
    pub gpu_acceleration: bool,
    /// 预览降采样尺寸
    pub preview_max_dimension: u32,
}
```

### 配置持久化

```rust
impl AppConfig {
    /// 加载配置（按优先级合并）
    pub fn load() -> Result<Self, StateError>;

    /// 保存用户覆盖的设置到磁盘
    pub fn save(&self) -> Result<(), StateError>;

    /// 读取配置值（按优先层级查找）
    pub fn get<T: DeserializeOwned>(&self, key: &ConfigKey) -> Result<T, StateError>;

    /// 设置配置值（写入 user_overrides）
    pub fn set<T: Serialize>(&self, key: &ConfigKey, value: T) -> Result<(), StateError>;

    /// 重置指定键为用户默认值
    pub fn reset(&self, key: &ConfigKey) -> Result<(), StateError>;

    /// 监听配置变更事件
    pub fn watch(&self, key: &ConfigKey, callback: Box<dyn Fn(ConfigEvent)>) -> WatchHandle;
}
```

配置存储在 `~/.config/photopipeline/settings.json`（Linux）/ `~/Library/Application Support/PhotoPipeline/settings.json`（macOS）/ `%APPDATA%\PhotoPipeline\settings.json`（Windows）。使用 JSON 格式以便于手动编辑和调试。

### 配置变更事件

```rust
pub enum ConfigEvent {
    Changed { key: ConfigKey, old_value: Option<ConfigValue>, new_value: ConfigValue },
    Reset { key: ConfigKey },
}
```

其他模块可以监听配置变更事件，在配置发生变化时即时响应。例如，当主题颜色变更时，UI 会立即更新。

### 自动硬件检测

```rust
pub struct DetectedConfig {
    pub cpu_cores: usize,
    pub total_memory: u64,         // 总内存（字节）
    pub available_memory: u64,     // 可用内存（字节）
    pub gpu_info: Option<GpuInfo>,
    pub monitor_color_space: Option<ColorSpace>,
    pub monitor_bit_depth: Option<u8>,
}

impl DetectedConfig {
    pub fn detect() -> Self {
        Self {
            cpu_cores: num_cpus::get(),
            total_memory: sys_info::mem_info().map(|m| m.total * 1024).unwrap_or(8_589_934_592),
            available_memory: sys_info::mem_info().map(|m| m.avail * 1024).unwrap_or(4_294_967_296),
            gpu_info: Self::detect_gpu(),
            monitor_color_space: Self::detect_monitor_profile(),
            monitor_bit_depth: None,
        }
    }
}
```

## FileLibrary：文件库

文件库是照片管理系统，负责维护导入照片的索引、缓存元数据、支持搜索和筛选。

### 核心结构

```rust
pub struct FileLibrary {
    /// 数据库连接
    db: Database,

    /// 内存缓存的条目
    cache: RwLock<LruCache<PathBuf, FileEntry>>,

    /// 最近导入的目录
    watched_directories: RwLock<Vec<WatchedDirectory>>,

    /// 文件系统事件监听器（新增/删除/修改）
    fs_watcher: FileSystemWatcher,
}

pub struct FileEntry {
    pub id: FileId,
    pub path: PathBuf,
    pub file_size: u64,
    pub file_hash: String,          // SHA-256
    pub imported_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub image_info: Option<ImageInfo>,
    pub metadata: Option<ImageMetadata>,
    pub tags: Vec<String>,
    pub rating: Option<u8>,
    pub collections: Vec<String>,
    pub is_favorite: bool,
    pub thumbnail_status: ThumbnailStatus,
    pub processing_status: ProcessingStatus,
}
```

### 数据库架构

文件库使用 SQLite 作为持久化后端：

```sql
CREATE TABLE files (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    path            TEXT UNIQUE NOT NULL,
    file_size       INTEGER NOT NULL,
    file_hash       TEXT NOT NULL,
    imported_at     TEXT NOT NULL,  -- ISO 8601
    modified_at     TEXT NOT NULL,
    is_favorite     INTEGER DEFAULT 0,
    rating          INTEGER,
    thumbnail_state INTEGER DEFAULT 0,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);

CREATE TABLE metadata (
    file_id         INTEGER PRIMARY KEY REFERENCES files(id),
    width           INTEGER,
    height          INTEGER,
    orientation     INTEGER,
    make            TEXT,
    model           TEXT,
    lens            TEXT,
    exposure_time   TEXT,
    f_number        REAL,
    iso             INTEGER,
    focal_length    REAL,
    date_taken      TEXT,
    latitude        REAL,
    longitude       REAL,
    altitude        REAL,
    color_space     TEXT,
    icc_profile     BLOB,
    -- EXIF 完整数据（JSON 序列化）
    exif_json       TEXT,
    xmp_text        TEXT
);

CREATE TABLE tags (
    file_id         INTEGER NOT NULL REFERENCES files(id),
    tag             TEXT NOT NULL,
    PRIMARY KEY (file_id, tag)
);

CREATE TABLE collections (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    name            TEXT NOT NULL,
    description     TEXT,
    cover_file_id   INTEGER REFERENCES files(id),
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);

CREATE TABLE collection_members (
    collection_id   INTEGER NOT NULL REFERENCES collections(id),
    file_id         INTEGER NOT NULL,
    sort_order      INTEGER NOT NULL,
    PRIMARY KEY (collection_id, file_id)
);

CREATE VIRTUAL TABLE files_fts USING fts5(
    path, tags, content='files', content_rowid='id'
);
```

### 导入

```rust
impl FileLibrary {
    /// 导入文件或目录到文件库
    pub fn import(&mut self, path: &Path) -> Result<Vec<FileId>, StateError>;

    /// 扫描目录中的新文件（增量导入）
    pub fn scan_directory(&mut self, dir: &Path) -> Result<usize, StateError>;

    /// 从文件库中移除文件（不移除原始文件）
    pub fn remove(&mut self, file_id: FileId) -> Result<(), StateError>;
}
```

导入流程：
1. 计算文件 SHA-256 哈希。
2. 检查是否已存在（通过路径和哈希双重验证）。
3. 使用 `imgcore-io` 读取元数据（不解码像素）。
4. 将 `FileEntry` 写入 SQLite 数据库。
5. 触发缩略图预生成。
6. 如果目录被监视，启动 `inotify` / `ReadDirectoryChanges` 监听器。

### 查询

```rust
impl FileLibrary {
    /// 根据筛选条件查询文件列表
    pub fn query(&self, filter: &FileFilter) -> Result<Vec<FileEntry>, StateError>;

    /// 全文搜索
    pub fn search(&self, query: &str, pagination: &Pagination) -> Result<Vec<FileEntry>, StateError>;

    /// 按日期范围查询
    pub fn by_date_range(&self, start: NaiveDate, end: NaiveDate) -> Result<Vec<FileEntry>, StateError>;

    /// 按相机型号查询
    pub fn by_camera(&self, make: &str, model: &str) -> Result<Vec<FileEntry>, StateError>;

    /// 按 GPS 坐标范围查询（地图视图的边界框）
    pub fn by_gps_bounds(&self, bounds: &GpsBounds) -> Result<Vec<FileEntry>, StateError>;
}

pub struct FileFilter {
    pub tags: Option<Vec<String>>,
    pub rating_min: Option<u8>,
    pub rating_max: Option<u8>,
    pub is_favorite: Option<bool>,
    pub collections: Option<Vec<String>>,
    pub file_types: Option<Vec<ImageFormat>>,
    pub date_taken: Option<DateRange>,
    pub modified: Option<DateRange>,
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub has_gps: Option<bool>,
    pub sort_by: SortField,
    pub sort_order: SortOrder,
    pub pagination: Pagination,
}
```

### 目录监视

```rust
pub struct WatchedDirectory {
    pub path: PathBuf,
    pub recursive: bool,
    pub auto_import: bool,
    pub last_scan: DateTime<Utc>,
}
```

目录监视使用操作系统原生的文件系统事件 API（Linux: `inotify`，macOS: `FSEvents`，Windows: `ReadDirectoryChangesEx`）。事件被聚合后以批量方式处理，避免频繁的数据库写入。

## SessionManager：会话管理

会话管理负责编辑状态的生命周期：创建、加载、保存、自动恢复。

### 核心结构

```rust
pub struct SessionManager {
    /// 当前活动会话
    active_session: RwLock<Option<Session>>,

    /// 最近打开的文件列表
    recent_files: RwLock<Vec<PathBuf>>,

    /// 自动保存定时器
    auto_save_handle: Mutex<Option<JoinHandle<()>>>,

    /// 备份路径
    backup_dir: PathBuf,
}

pub struct Session {
    pub id: SessionId,
    pub file_path: Option<PathBuf>,     // 正在编辑的文件
    pub file_hash: Option<String>,
    pub graph: Graph,                    // DAG 图
    pub history: UndoHistory,           // 撤消/重做历史
    pub view_state: ViewState,          // 查看状态（缩放、平移、窗口布局）
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub is_dirty: bool,                 // 是否有未保存的修改
}
```

### 会话持久化

```rust
impl Session {
    /// 将会话保存到磁盘
    pub fn save(&self, path: &Path) -> Result<(), StateError>;

    /// 从磁盘加载会话
    pub fn load(path: &Path) -> Result<Self, StateError>;

    /// 导出为独立文件（嵌入所有依赖）
    pub fn export_snapshot(&self, path: &Path) -> Result<(), StateError>;
}
```

会话保存为 `.pps`（PhotoPipeline Session）文件，是包含以下内容的 ZIP 包：

```
session.pps/
├── session.json          # 会话元数据
├── graph.json            # DAG 图结构 + 节点参数
├── view_state.json       # 查看状态
├── undo_history.json     # 撤消历史
└── preview.png           # 当前编辑状态的预览缩略图
```

### 自动保存

```rust
impl SessionManager {
    pub fn start_auto_save(&self, interval: Duration) {
        let interval = interval.as_secs().max(10); // 最少 10 秒
        let manager = self.clone();

        self.auto_save_handle.lock().unwrap() = Some(std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(interval));
                if let Err(e) = manager.auto_save_current() {
                    log::error!("Auto-save failed: {}", e);
                }
            }
        }));
    }

    fn auto_save_current(&self) -> Result<(), StateError> {
        let session = self.active_session.read().unwrap();
        if let Some(ref session) = *session {
            if session.is_dirty {
                let backup_path = self.backup_dir.join(format!("{}.pps", session.id));
                session.save(&backup_path)?;
            }
        }
        Ok(())
    }
}
```

自动保存默认间隔 60 秒。如果应用崩溃，下次启动时检测到自动保存的备份文件，提示用户恢复。

### 最近文件

```rust
impl SessionManager {
    pub fn add_recent_file(&self, path: &Path);
    pub fn recent_files(&self) -> Vec<PathBuf>;
    pub fn clear_recent_files(&self);
}
```

最近文件列表存储在 `settings.json` 中，最多保留 20 条。

## 配置变更的传播

当有配置变更时，`AppConfig` 通过事件通知感兴趣的模块：

```mermaid
sequenceDiagram
    participant User
    participant TUI
    participant CFG as AppConfig
    participant DAG as DAG Engine
    participant COLOR as Color Manager

    User->>TUI: 修改"工作色域"为 ProPhoto
    TUI->>CFG: set("processing.working_color_space", ProPhoto)
    CFG->>CFG: 写入 user_overrides
    CFG->>CFG: 触发事件
    CFG-->>DAG: ConfigEvent::Changed
    CFG-->>COLOR: ConfigEvent::Changed
    COLOR->>COLOR: 重建色彩转换缓存
    DAG->>DAG: 标记需要重新预览的节点
    DAG-->>TUI: 预览刷新
    User->>TUI: 看到新色域下的预览效果
```

## 与 DAG 引擎的联动

文件库中的图像打开后，`Session` 中的 `graph` 接管编辑状态。保存会话时，整个 DAG 图（节点、边、参数值）都被序列化。加载会话时，`SessionManager` 重新构建 DAG 图并触发首次渲染。

```mermaid
flowchart LR
    FL[FileLibrary<br/>选择照片] -->|open| SESS[Session<br/>创建新会话]
    SESS -->|initialize| DAG[DAG Engine<br/>加载初始图]
    USR[用户编辑] -->|修改节点| DAG
    DAG -->|脏追踪| DAG
    USR -->|保存| SESS
    SESS -->|序列化 graph.json| DISK[(磁盘)]
    DISK -->|加载| SESS
    SESS -->|反序列化| DAG
```

## 启动流程

应用启动时，各状态模块的初始化顺序：

```
1. AppConfig::load()           → 读取设置和硬件检测
2. SessionManager::new()       → 检查自动保存备份
3. SessionManager::load_recent() → 加载最近文件列表
4. FileLibrary::new()          → 连接数据库，重建索引
5. FileLibrary::scan_watched_dirs() → 增量扫描
6. SessionManager::start_auto_save() → 启动自动保存定时器
```

## 代码规模估算

| 组件 | 预计行数 |
|------|----------|
| AppConfig 结构 + 持久化 | ~500 |
| 配置层级 / 事件 | ~300 |
| 硬件检测 | ~200 |
| FileLibrary 文件操作 | ~400 |
| SQLite 模型 + 查询 | ~500 |
| FTS 全文搜索 | ~200 |
| 目录监视 | ~300 |
| Session 结构 + 持久化 | ~400 |
| SessionManager 生命周期 | ~350 |
| 自动保存 / 崩溃恢复 | ~250 |
| 启动流程 / 初始化 | ~200 |
| 测试 | ~500 |
| **合计** | **~4,100** |

## 性能目标

| 场景 | 目标性能 |
|------|----------|
| 应用配置加载 | < 5 ms |
| 配置读写（热路径） | < 0.1 ms |
| 导入 100 张照片（仅元数据） | < 500 ms |
| 文件库搜索（10000 条记录） | < 50 ms |
| 会话保存（100 节点 DAG） | < 100 ms |
| 会话加载（100 节点 DAG） | < 150 ms |
| 目录监视触发响应延迟 | < 1 s |
| 自动保存对主线程的阻塞 | < 10 ms |

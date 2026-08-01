# imgcore SP3 设计 spec: Tauri 后端 + 批处理 + 分组 + 缩略图

- **日期**: 2026-07-19
- **范围**: 子项目 3 / 4 (`SP3`)
- **关联仓库**: PhotoPipeline
- **依赖**: SP1(核心 + DAG + 插件) + SP2(格式 I/O + 色彩/元数据)已完成

> **本文档为设计 spec**,不包含实现代码。所有接口均以"职责 / 输入 / 输出 / 不变量 / 错误"五元组描述,实现时由代码填充。

---

## 目录

1. [全局架构与依赖关系](#1-全局架构与依赖关系)
2. [SP3 范围与不在范围内](#2-sp3-范围与不在范围内)
3. [SP3 架构总览](#3-sp3-架构总览)
4. [SP3 模块布局](#4-sp3-模块布局)
5. [关键接口契约](#5-关键接口契约)
6. [数据流与时序](#6-数据流与时序)
7. [完备性深度审视](#7-完备性深度审视)
8. [测试策略](#8-测试策略)
9. [验收标准](#9-验收标准)
10. [工作量与时间线](#10-工作量与时间线)
11. [风险与缓解](#11-风险与缓解)
12. [附录:Tauri 完整 command 清单](#12-附录tauri-完整-command-清单)
13. [附录:平台配置](#13-附录平台配置)
14. [附录:术语表](#14-附录术语表)

---

## 1. 全局架构与依赖关系

### 1.1 SP3 在全系统中的位置

```
SP1 (核心 + DAG + 插件) ─┐
                          ├── SP3 (Tauri 后端 + 批处理 + 分组 + 缩略图) ── SP4 (Web 前端)
SP2 (格式 I/O + 色彩) ───┘
```

1. **SP1 提供**: ImageF32(32 位浮点)、ImageOp trait、DAG 引擎、撤销/重做、JSON Schema
2. **SP2 提供**: CodecRegistry、IccTransform、EXIF、GPS
3. **SP3 提供**: Tauri 2 后端命令、批处理调度、缩略图生成、文件库、应用状态持久化、DAG per-layer 并行
4. **SP4 消费**: SP3 的 Tauri commands 和 events

### 1.2 SP3 在 SP1/SP2 接口上的叠加

| SP1/SP2 接口 | SP3 如何使用 | 改动? |
|--------------|-------------|------|
| `ImageF32` | 缩略图/DAG 节点返回值 | 无 |
| `ImageOp` | DAG 节点(SP1+SP2 已实装) | 无 |
| `Graph` | 批处理调度(per-layer 并行) | SP3 新增 layer-parallel |
| `Scheduler` | 多文件批处理 | SP3 包装 |
| `CodecRegistry` | 文件读/写 | 无 |
| `CancelToken` | 批处理取消 | 跨线程传播 |
| `MetaDataBag` | 缩略图 EXIF Orientation 自动应用 | 无 |
| **Tauri 2 集成**(新) | commands / events / app state | 新增 |
| **本地 JSON 存储**(新)| 应用状态持久化 | 新增 |
| **rayon 线程池**(新)| 批处理文件级 + DAG 层内并行 | 新增 |

---

## 2. SP3 范围与不在范围内

### 2.1 SP3 包含

| 模块 | 内容 |
|------|------|
| **Tauri 2 后端** | 18 个 invoke commands + 6 个 events + 应用状态机 |
| **批处理调度** | 每文件独立 worker(rayon)+ DAG per-layer 并行 |
| **实时预览** | Smart debounce(滑块 100ms,按钮即时) |
| **文件库** | 增/删/列表,用户手动选择 + 拍摄日期自动分组 |
| **缩略图生成** | 4 尺寸(16/64/256/1024)内存 LRU 缓存,EXIF Orientation |
| **应用状态持久化** | 本地 JSON 目录(DAG 预设、文件库、应用设置、错误日志) |
| **撤销** | DAG 节点参数级(SP1 已有 UndoStack) |
| **错误隔离** | 单文件失败不阻塞其他,UI 展示错误列表 |
| **DAG per-layer 并行** | 同一层节点用 rayon par_iter 并行 |
| **平台** | Linux + Windows |

### 2.2 SP3 不包含(转交后续)

| 内容 | 移交 |
|------|------|
| Web 前端节点编辑器 / 画廊 UI | SP4 |
| 在线地图 / Leaflet | SP4 |
| 缩略图持久化(LMDB) | 后期(SP3 用内存 LRU) |
| 文件句柄 LRU | 后期 |
| 内存预算监控 | 后期 |
| GPU 算子编译到 shader | SP5+ |
| C2PA Content Authenticity | SP5+ |
| macOS / iOS bundle | 后期 |
| 云同步 / 多端协作 | 后期 |
| 单元测试覆盖率 ≥ 80% 的 lint gate | 后期(SP3 至少 ≥ 70%) |
| 缩略图外部缓存(LMDB/SQLite) | 后期 |
| 拼写检查、版本迁移 | 后期 |

---

## 3. SP3 架构总览

```
┌─────────────────────────────────────────────────────────────────┐
│                  Tauri 2 桌面应用(imgcore)                       │
├─────────────────────────────────────────────────────────────────┤
│  Web 前端(SP4)        Tauri commands / events                     │
│  ↑ invoke() / listen()  ↑                                       │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │         imgcore-tui crate(后端胶水)                      │   │
│  │  - commands:18 个                                        │   │
│  │  - events:6 个(批量进度 / 预览 / 缩略图 / 错误)         │   │
│  │  - 应用状态:`Arc<RwLock<AppState>>`                       │   │
│  │  - 权限:完整系统路径(高级用户)                           │   │
│  └────────┬──────────────────────────────────────────────┘   │
│           │                                                    │
│  ┌────────▼────────┐  ┌─────────────────┐  ┌──────────────┐ │
│  │imgcore-tasks   │  │imgcore-thumb    │  │imgcore-state  │ │
│  │- 批处理调度    │  │- 缩略图生成     │  │- JSON 持久化  │ │
│  │- per-layer     │  │- 4 尺寸 LRU     │  │- 错误日志     │ │
│  │  parallel     │  │  (内存缓存)     │  │- 撤销栈       │ │
│  │- 错误隔离      │  │- EXIF 旋转      │  │- DAG 预设     │ │
│  └────────┬────────┘  └────────┬────────┘  └──────┬───────┘ │
│           │                  │                  │            │
│  ┌────────▼──────────────────▼──────────────────▼──────┐    │
│  │         复用:SP1 核心(DAG, ImageOp) +               │    │
│  │              SP2 格式 I/O(CodecRegistry)              │    │
│  └─────────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────────────┘
```

### 3.1 关键不变量

1. **错误隔离**: 单文件失败不阻塞其他文件继续
2. **DAG per-layer 并行**: 同一拓扑层节点用 rayon `par_iter` 并行
3. **实时预览 debounce**: 滑块停止 100ms 后触发重算,按钮立即
4. **缩略图内存优先**: 不持久化,重启重新生成
5. **完整路径权限**: Tauri capability 配置允许任意路径(高级用户模式)
6. **状态本地 JSON**: `~/.imgcore/` 目录存所有应用状态

---

## 4. SP3 模块布局

### 4.1 crate 布局

```
PhotoPipeline/crates/
├── imgcore-tasks/                # 批处理调度 (新)
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs
│   │   ├── task.rs              # 单文件任务
│   │   ├── batch.rs             # 多文件批处理
│   │   ├── progress.rs          # 进度事件
│   │   ├── group.rs             # 文件分组
│   │   ├── cancel.rs            # CancelToken 包装
│   │   └── errors.rs
│   └── tests/
│       ├── batch_test.rs
│       └── parallel_test.rs
│
├── imgcore-thumb/                # 缩略图 (新)
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs
│   │   ├── cache.rs             # LRU 缓存
│   │   ├── generate.rs          # 生成逻辑
│   │   ├── size.rs              # 4 尺寸
│   │   └── errors.rs
│   └── tests/thumb_test.rs
│
├── imgcore-state/                # 状态持久化 (新)
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs
│   │   ├── persist.rs          # JSON 读写
│   │   ├── app_state.rs         # AppState 结构
│   │   ├── preset.rs            # DAG Preset
│   │   ├── library.rs           # 文件库
│   │   └── errors.rs
│   └── tests/state_test.rs
│
├── imgcore-tui/                  # Tauri 后端胶水 (新)
│   ├── Cargo.toml
│   ├── tauri.conf.json           # Tauri 配置
│   ├── capabilities/default.json # 权限
│   ├── src/
│   │   ├── lib.rs
│   │   ├── commands.rs          # 18 个 Tauri commands
│   │   ├── events.rs            # 6 个 events
│   │   ├── state.rs             # AppState
│   │   └── runtime.rs           # tokio runtime 配置
│   └── tests/command_test.rs
│
└── (SP1+SP2 crates 复用)
```

---

## 5. 关键接口契约

### 5.1 BatchTask trait

| 项 | 说明 |
|---|------|
| **职责** | 单文件任务的执行单元(读 → 处理 → 写) |
| **输入** | file_id, source_path, output_path, preset(DAG), context: &OpContext |
| **输出** | TaskResult { output: SharedImage, meta: MetaDataBag, stats: TaskStats } |
| **不变量** | - 单个 task 失败产生 TaskResult::Err,不影响其他 task<br>- 同一文件可被多个 task 共享(只读快照) |
| **错误** | IoError / OpError / TaskError(stuck/timeout) |

### 5.2 BatchScheduler

| 项 | 说明 |
|---|------|
| **职责** | 多文件批处理调度,每文件独立 worker,DAG per-layer 并行 |
| **输入** | batch_id, preset_id, file_ids: Vec<file_id>, output_dir: Path |
| **输出** | BatchResult { success: Vec, failed: Vec<(file_id, IoError)>, total_ms: u64 } |
| **不变量** | - per-file 独立,失败不阻塞其他文件<br>- DAG per-layer 用 rayon par_iter 并行<br>- 进度通过 channel 广播<br>- 整体可通过 CancelToken 取消 |
| **错误** | BatchError(PresetNotFound, IOError, DAGExecutionError) |

### 5.3 ThumbnailCache

| 项 | 说明 |
|---|------|
| **职责** | 多尺寸缩略图 LRU 内存缓存,无磁盘持久化 |
| **输入** | file_id, size: ThumbnailSize(16/64/256/1024), source_image: &ImageF32 |
| **输出** | `Arc<ImageF32>`(小尺寸缩略图) |
| **不变量** | - LRU 默认 100MB 内存预算<br>- 4 尺寸独立缓存<br>- EXIF Orientation 自动应用<br>- 重新调用相同 size 从缓存返回 |
| **错误** | OutOfMemory / DecodeError(原图损坏) |

### 5.4 FileLibrary

| 项 | 说明 |
|---|------|
| **职责** | 内存中维护文件库 + 分组 + 缩略图引用 |
| **输入** | file_id / group_id / path |
| **输出** | FileEntry { id, path, size, mtime, group_ids: Vec } |
| **不变量** | - file_id 全局唯一(UUID)<br>- 一个文件可属于多个分组<br>- 删除文件不删除缩略图(自动 LRU 清理) |
| **错误** | NotFound / DuplicateFile |

### 5.5 AppState

| 项 | 说明 |
|---|------|
| **职责** | 整个应用的状态机,可序列化持久化 |
| **输入** | AppState { presets: `Vec<Preset>`, library: FileLibrary, settings: Settings, last_batch: `Option<BatchState>` } |
| **输出** | JSON 文件 `~/.imgcore/state.json` |
| **不变量** | - 全部字段 Serialize+Deserialize<br>- preset 由 UUID 标识<br>- 文件库路径可重定位(sp1 移动后路径自动更新) |
| **错误** | IoError / SerdeError / VersionMismatch |

### 5.6 TauriCommand(每个 command 的契约)

#### read_file(file_id) → (ImageF32, MetaDataBag)
- **职责**: 读取完整图像(用于画廊大图)
- **错误**: NotFound / IoError / DecodeError

#### run_batch(preset_id, file_ids) → batch_id
- **职责**: 启动批处理(异步返回)
- **错误**: PresetNotFound / InvalidFileIds / AlreadyRunning

#### read_thumbnails(file_ids, size) → Vec<ImageF32>
- **职责**: 批量缩略图生成
- **输入**: file_ids (≤ 100), size (16/64/256/1024)
- **输出**: Vec<ImageF32>(小尺寸)
- **错误**: NotFound / DecodeError

#### set_dag_param(node_id, params) → ()
- **职责**: 实时预览:修改 DAG 节点参数
- **触发**: invoke → debounce 100ms → emit('preview_updated')
- **错误**: InvalidNode / InvalidParam

#### 完整 18 个 commands 见附录 §12

### 5.7 TauriEvent(6 个)

| Event | Payload | 触发 |
|-------|---------|------|
| `batch_progress` | `{batch_id, done, total, current_file}` | 每文件完成 |
| `preview_updated` | `{node_id, image_id, status}` | 实时预览重算完成 |
| `thumbnail_ready` | `{file_id, size, image_id}` | 缩略图生成完成 |
| `log_error` | `{file_id, error}` | 错误发生 |
| `state_changed` | `{kind, value}` | 状态变更(批处理开始/结束等) |
| `settings_changed` | `{settings}` | 用户修改设置 |

### 5.8 Preset(保存的 DAG)

| 项 | 说明 |
|---|------|
| **职责** | 可复用的 DAG 处理流程(含节点、参数、连接) |
| **格式** | 复用 SP1 的 `PersistedGraph` + 参数 + metadata |
| **存储** | `~/.imgcore/presets/<uuid>.json` |
| **不变量** | Schema version 显式;导入时迁移或拒绝 |

### 5.9 Settings(应用设置)

```rust
struct Settings {
    gps_provider: GpsProvider,    // Gaode / Baidu / Google / None
    gps_api_keys: HashMap<GpsProvider, String>,  // secret
    smart_debounce_ms: u64,       // 默认 100
    thumbnail_cache_mb: u64,      // 默认 100
    raw_engine: RawEngine,        // LibRaw / libraw-rs
    default_output_format: String, // jxl / avif / jpeg
    default_output_dir: Option<Path>,
    // SP2 编码默认参数
    default_jxl_effort: i64,
    default_jxl_distance: f64,
    // ...
}
```

### 5.10 Error 类型(`thiserror`)

```rust
#[derive(Debug, Error)]
pub enum BatchError {
    #[error("preset not found: {0}")] PresetNotFound(Uuid),
    #[error("invalid file ids: {0}")] InvalidFileIds(String),
    #[error("batch already running: {0}")] AlreadyRunning(Uuid),
    #[error("task error: {0}")] TaskError(#[from] TaskError),
    #[error("DAG execution failed: {0}")] DAG(#[from] imgcore_dag::DagError),
    #[error("I/O error: {0}")] Io(#[from] imgcore_io::IoError),
    #[error("internal: {0}")] Internal(String),
}
```

---

## 6. 数据流与时序

### 6.1 单文件 DAG 执行时序

```
[Run DAG node for file X]
   ↓
file_id → path lookup → read file
   ↓ SP2 CodecRegistry.read()
ImageF32 (camera native / sRGB)
   ↓
DAG topological sort
   ↓
for each layer:
   layer.par_iter() → execute nodes in parallel via rayon
   for each node in layer:
       - Acquire read lock briefly to read op + inputs
       - Release lock, execute op (CPU bound, no lock)
       - Acquire write lock briefly to commit outputs
   ↓
DAG output image
   ↓
Encoder (SP2 CodecRegistry.write())
   ↓
file in output dir
   ↓
emit('batch_progress', { done++, total, current_file })
```

### 6.2 实时预览(滑块拖动)时序

```
[User drags exposure slider from 0 → 1.0]
   ↓
Frontend debounce (100ms)
   ↓
invoke('set_dag_param', { node_id, params: {ev: 1.0} })
   ↓
Backend: Scheduler.set_param(node_id, params)
   ↓
Wait for 100ms no more updates
   ↓
Evaluate just the affected node (and downstream)
   ↓
emit('preview_updated', { node_id, image_id, status: 'success' })
   ↓
Frontend updates preview canvas
```

### 6.3 批处理启动与进度广播时序

```
[Frontend] invoke('run_batch', { preset_id, file_ids, output_dir })
   ↓
[Backend] BatchScheduler::run
   ↓
Create batch_id
   ↓
Spawn rayon thread pool
   ↓
for each file in file_ids (in parallel, par_iter):
   read file (SP2)
   ↓
   execute DAG
   ↓
   write output file (SP2)
   ↓
   send progress_msg: { done++, total, current_file }
   ↓
   main thread receive progress_msg
   emit('batch_progress', { ... })
   ↓
All done
   ↓
emit('batch_complete', { success: Vec, failed: Vec })
```

### 6.4 缩略图生成时序

```
[Frontend] invoke('read_thumbnails', { file_ids, size: 256 })
   ↓
[Backend] ThumbnailCache.get_or_generate(file_id, size)
   ↓
if cached:
   return cached
else:
   read file (SP2)
   ↓
   resize to 256x256 (bilinear)
   ↓
   apply EXIF Orientation
   ↓
   convert to f32 RGBA
   ↓
   cache in LRU
   return ImageF32
   ↓
   emit('thumbnail_ready', { file_id, size, image_id })
```

### 6.5 应用启动时序

```
[User launches imgcore.exe / .app]
   ↓
Tauri 2 process starts
   ↓
init tokio runtime (1 worker thread)
   ↓
Load AppState from ~/.imgcore/state.json (if exists)
   ↓
init rayon thread pool (8 threads)
   ↓
init ThumbnailCache (LRU 100MB)
   ↓
init BatchScheduler (single instance)
   ↓
Webview loads SP4 frontend from static assets
   ↓
ready to accept Tauri commands
```

### 6.6 应用退出时序

```
[User closes app]
   ↓
emit('state_changed', { kind: 'shutdown' })
   ↓
Save AppState to ~/.imgcore/state.json
   ↓
Cancel any running batch
   ↓
Drain active tasks (timeout 5s)
   ↓
Close file handles
   ↓
Tauri shutdown
   ↓
Process exit
```

### 6.7 错误隔离时序

```
BatchScheduler running 1000 files
   ↓
File #47 fails (corrupt RAW)
   ↓
Task::run returns Err
   ↓
scheduler records (file_id_47, error) → continue
   ↓
Other 999 files proceed unaffected
   ↓
When all done:
   ↓
emit('batch_complete', {
     success: [file_0..file_46, file_48..file_999],
     failed: [{ file_id: 47, error: "..." }]
   })
   ↓
Frontend shows error list with "retry" / "skip" buttons
```

### 6.8 分组创建与文件添加时序

```
[User selects 50 files, clicks "Group as Vacation2024"]
   ↓
Frontend: invoke('create_group', { name: 'Vacation2024', file_ids: [...] })
   ↓
Backend: FileLibrary.create_group(name, file_ids) → group_id
   ↓
Store in in-memory FileLibrary
   ↓
Mark AppState.dirty = true
   ↓
emit('state_changed', { kind: 'group_created' })
   ↓
Auto-save AppState (every 5s when dirty)
```

### 6.9 应用状态自动保存

```
AppState.dirty set after any mutation
   ↓
Background tokio task loops every 5s:
   if dirty: write state.json atomically (temp file + rename)
   ↓
[App close]: flush + write
   ↓
[Tauri crash]: at most 5s of state loss
```

---

## 7. 完备性深度审视

### 7.1 SP3 补足清单 (C1-C20)

| ID | 项目 | 来源 | 状态 |
|----|------|------|------|
| C1 | BatchScheduler per-file 独立 | §5.2 | P0 |
| C2 | 错误隔离(单文件失败不阻塞) | §5.2 不变量 | P0 |
| C3 | DAG per-layer rayon 并行 | §5.2 不变量 | P0 |
| C4 | CancelToken 跨线程传播 | §5.1 复用 SP1 | P0 |
| C5 | Smart debounce 实时预览(滑块 100ms) | §5.6.2 | P0 |
| C6 | 缩略图 LRU 4 尺寸(内存缓存) | §5.3 | P0 |
| C7 | EXIF Orientation 自动应用 | §5.3 | P0 |
| C8 | 18 个 Tauri commands 完整 | §5.6 | P0 |
| C9 | 6 个 Tauri events | §5.7 | P0 |
| C10 | AppState 本地 JSON 持久化 | §5.5 | P0 |
| C11 | Preset 保存/加载(uuid) | §5.8 | P0 |
| C12 | 文件库(增/删/分组) | §5.4 | P0 |
| C13 | 错误日志查询(UI 可读) | §12 | P0 |
| C14 | 应用设置持久化(GPS key 等) | §5.9 | P0 |
| C15 | tokio runtime + rayon 线程池 | §6.5 | P0 |
| C16 | Linux + Windows 平台 | §4.1 | P0 |
| C17 | Tauri 2 完整集成 | §5.6 | P0 |
| C18 | Capability 配置(完整路径) | §13 | P0 |
| C19 | 自动保存机制(5s 间隔) | §6.9 | P1 |
| C20 | 退出时 flush 状态 | §6.6 | P1 |

### 7.2 与 SP1 接口的一致性

| SP1 接口 | SP3 使用方式 | 确认 |
|---------|-------------|------|
| ImageF32 | DAG 节点 / 缩略图 / 全图 | ✅ 复用 |
| ImageOp | DAG 节点(SP1+SP2 已实装) | ✅ |
| Graph | 批处理任务包装 | ✅ |
| Scheduler | per-layer 并行调度(扩展) | ✅ |
| CodecRegistry | 读/写 + 缩略图读 | ✅ |
| CancelToken | 跨线程传播 | ✅ 复用 |
| MetaDataBag | 传递 + 持久化 | ✅ 复用 |

### 7.3 与 SP2 接口的一致性

| SP2 接口 | SP3 使用 | 确认 |
|---------|---------|------|
| CodecRegistry | ✓ | ✅ |
| ImageReader / ImageWriter | ✓ | ✅ |
| FormatDetector | 仅全图读(不缩略图) | ✅ |
| IoError | 包装为 BatchError::Io | ✅ |
| IccTransform | 不直接使用(原图保留色彩) | ✅ |
| 3D LUT | 不直接使用(DAG 中节点) | ✅ |
| EXIF / IPTC / XMP | 用于分组(拍摄日期) + 缩略图 Orientation | ✅ |
| GaodeProvider | Settings 配置 + geocode_query | ✅ |

---

## 8. 测试策略

### 8.1 测试金字塔

```
            ╔══════════════════╗
            ║      E2E         ║  ≥ 30 case(Tauri command 流程)
            ╠══════════════════╣
            ║  Integration     ║  ≥ 40 case(批处理/缩略图/分组)
            ╠══════════════════╣
            ║  Unit Tests     ║  ≥ 30 case
            ╠══════════════════╣
            ║  Adversarial    ║  ≥ 10 case(错误/取消/并发)
            ╠══════════════════╣
            ║  Fuzz           ║  ≥ 3 target
            ╚══════════════════╝
```

### 8.2 单元测试

| 模块 | 测试数 |
|------|--------|
| BatchScheduler | 8 |
| ThumbnailCache | 6 |
| FileLibrary | 6 |
| AppState 持久化 | 4 |
| Preset | 4 |
| Settings | 2 |

### 8.3 集成测试(40 case)

**类别 1: 批处理调度(15)**
- 单文件处理完成
- 多文件并行(10 张图)
- 错误隔离(1 张图损坏,9 张图继续)
- 批处理取消(运行中取消)
- 进度事件顺序
- per-layer 并行加速
- 空批处理
- 单文件 + 多文件混合
- 输出目录不存在
- 输出目录权限拒绝
- 文件不存在(中途删除)
- ... 

**类别 2: 缩略图(10)**
- 4 尺寸生成
- 缓存命中
- 缓存淘汰(LRU)
- EXIF Rotation 1-8
- 灰度图 / RGB / RGBA
- 损坏文件
- 大图(10000x10000)
- 并发生成
- ... 

**类别 3: 文件库 + 分组(10)**
- 添加文件
- 删除文件
- 创建分组
- 添加到分组
- 跨分组文件
- 拍摄日期自动分组
- 持久化往返
- 并发修改
- ... 

**类别 4: 应用状态 + Tauri 集成(5)**
- 状态保存/加载
- 设置修改触发 state_changed
- 启动时加载
- 退出时 flush
- 异常退出恢复

### 8.4 对抗测试(10 case)

| 类别 | 输入 | 预期 |
|------|------|------|
| 损坏 RAW | 0 字节 / 截断 | 错误隔离,其他文件继续 |
| 巨大文件 | 10000x10000 | OOM 优雅处理 |
| 并发 | 100 个 Tauri command 同时 | 锁正确 |
| 中断批处理 | 1000 个文件 50% 处取消 | 状态可恢复 |
| 状态损坏 | state.json 截断 | 备份恢复 |
| 路径太长 | 4096 字节路径 | 失败优雅 |
| Unicode 路径 | 中文/日文 | 正确 |
| 重复文件 | 同文件多次添加 | 去重 |
| 缩略图竞争 | 同时 10 个缩略图 | 无竞态 |
| 持久化期间崩溃 | 写时 kill | 不损坏 state.json |

### 8.5 Fuzzing (3 targets)

| Target | 输入 | 验证 |
|--------|------|------|
| `batch_executor` | 任意 task 配置 | 不 panic |
| `app_state_persistence` | 任意 JSON | roundtrip |
| `preset_serde` | 任意 DAG | 不 panic |

### 8.6 性能基准

| 基准 | 目标 |
|------|------|
| 100 张 4K 图批处理 | < 5 min |
| 单张 4K 图处理 | < 3 s |
| 缩略图生成 100 张 16x16 | < 1 s |
| DAG per-layer 10 节点 | > 4x 加速比 |
| 实时预览 debounce 响应 | < 150 ms |

---

## 9. 验收标准

SP3 完成必须**全部满足**(18 项):

1. ✅ **18 个 Tauri commands** 全部可用,无 unwrap/panic
2. ✅ **6 个 Tauri events** 正确广播
3. ✅ **批处理调度** 每文件独立 + DAG per-layer 并行
4. ✅ **错误隔离** 单文件失败不阻塞其他
5. ✅ **实时预览** Smart debounce(滑块 100ms)
6. ✅ **缩略图 4 尺寸 LRU 内存缓存** 100MB 默认
7. ✅ **EXIF Orientation 自动应用** 8 个方向
8. ✅ **文件库 + 分组** 增/删/创建/拍摄日期自动
9. ✅ **应用状态持久化** `~/.imgcore/state.json`
10. ✅ **Preset 保存/加载** uuid 标识 + 版本
11. ✅ **Settings 持久化** GPS key 等
12. ✅ **Linux + Windows 平台** CI 都跑
13. ✅ **Tauri 2 完整集成** capability + events
14. ✅ **退出时 flush + 自动保存** 5s 间隔
15. ✅ **错误日志查询 command** (`get_error_log`)
16. ✅ **DAG per-layer 并行加速** ≥ 4x(10 节点)
17. ✅ **Unit tests ≥ 30 case**
18. ✅ **cargo clippy -D warnings** + **fmt --check**

---

## 10. 工作量与时间线

| 模块 | 工作量(单人周) | LOC |
|------|---------------|-----|
| imgcore-state(JSON 持久化) | 1.5 周 | ~600 |
| imgcore-thumb(缩略图) | 1 周 | ~400 |
| imgcore-tasks(批处理 + per-layer 并行) | 2.5 周 | ~1200 |
| imgcore-tui(Tauri 胶水) | 2 周 | ~1500 |
| 测试 + 集成 + fuzz + CI | 1.5 周 | ~800 |
| **合计** | **8.5 周(单人)** | **~4500 LOC** |

**建议阶段**:
- M3.1: imgcore-state + AppState + 持久化(2 周)
- M3.2: imgcore-thumb + 缩略图 LRU(1.5 周)
- M3.3: imgcore-tasks + BatchScheduler + per-layer 并行(2.5 周)
- M3.4: imgcore-tui + Tauri 集成(2 周)
- M3.5: 测试 + fuzz + CI + 验收(1 周)

---

## 11. 风险与缓解

| 风险 | 等级 | 缓解 |
|------|------|------|
| Tauri 2 与 tokio 集成复杂度 | 中 | 用 `tauri::async_runtime` 包装 tokio |
| Webview(SP4)未完成时无前端测试 | 中 | 用 `tauri::test` 模拟 invoke |
| 大批处理(10000+ 张)内存峰值 | 高 | 显式 chunked execution,每批 100 张 |
| Tauri capability 越权 | 中 | 走完整路径(用户明确选择) |
| Windows 路径长度限制 | 中 | 用 `\\?\` 前缀 |
| rayon + tokio runtime 冲突 | 中 | rayon 独立线程池 |
| Tauri 2 升级破坏 | 低 | 锁定 minor version |
| JSON 状态损坏 | 中 | atomic write(写 tmp + rename) |
| 缩略图内存耗尽 | 中 | LRU 强制淘汰 |
| GPS API key 泄露 | 中 | 不写入日志,UI 配置 |
| 批处理过程中文件被外部修改 | 中 | snapshot path,失败重试一次 |

---

## 12. 附录:Tauri 完整 command 清单

### 文件管理(5)
1. `list_files(folder: Path) -> Vec<FileEntry>` 扫描目录
2. `add_files(paths: Vec<Path>) -> Vec<FileEntry>` 添加文件
3. `remove_files(file_ids: Vec<Uuid>) -> ()`
4. `read_file(file_id: Uuid) -> (ImageF32, MetaDataBag)` 读全图
5. `read_thumbnails(file_ids: Vec<Uuid>, size: ThumbnailSize) -> Vec<ImageF32>`

### 分组(4)
6. `create_group(name: String, file_ids: Vec<Uuid>) -> Uuid`
7. `delete_group(group_id: Uuid) -> ()`
8. `add_to_group(file_ids: Vec<Uuid>, group_id: Uuid) -> ()`
9. `list_groups() -> Vec<Group>`

### Preset(3)
10. `get_preset(preset_id: Uuid) -> Preset`
11. `save_preset(preset_id: Uuid, preset: Preset) -> ()`
12. `list_presets() -> `Vec<Preset>``

### 批处理(3)
13. `run_batch(preset_id: Uuid, file_ids: Vec<Uuid>, output_dir: Path) -> Uuid` (batch_id)
14. `run_batch_cancel(batch_id: Uuid) -> ()`
15. `get_batch_state(batch_id: Uuid) -> BatchState`

### DAG 实时预览(2)
16. `set_dag_param(node_id: Uuid, params: Value) -> ()`
17. `get_dag_state() -> Preset`

### 状态(3)
18. `get_settings() -> Settings`
19. `set_settings(value: Settings) -> ()`
20. `get_error_log(file_id: Option<Uuid>) -> Vec<IoError>`

### 地理编码(2)
21. `geocode_query(lat: f64, lon: f64) -> Address`
22. `geocode_search(query: String) -> Vec<Coordinates>`

**总计: 22 个 invoke commands**(原计划 18 + 4 个扩展)

---

## 13. 附录:平台配置

### 13.1 Tauri 2 config(`tauri.conf.json`)

```json
{
  "build": {
    "frontendDist": "../frontend/dist",
    "devUrl": "http://localhost:5173"
  },
  "app": {
    "windows": [{ "title": "imgcore" }],
    "security": { "csp": null }
  },
  "bundle": { "active": true, "targets": "all" }
}
```

### 13.2 Capability(`capabilities/default.json`)

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "imgcore capability (advanced user: full path access)",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "core:window:default",
    "core:event:default",
    "fs:default",
    "fs:allow-read-file",
    "fs:allow-write-file",
    "fs:allow-read-dir",
    "fs:allow-exists",
    {
      "identifier": "fs:scope",
      "allow": [{ "path": "**" }]
    }
  ]
}
```

### 13.3 Linux CI

```yaml
# .github/workflows/ci-linux.yml
- name: Install Linux deps
  run: |
    sudo apt-get update
    sudo apt-get install -y lcms2-dev libraw-dev libjxl-dev libheif-dev libdav1d-dev
    sudo apt-get install -y libwebkit2gtk-4.1-dev librsvg2-dev
    # Tauri 2 deps for Linux
- name: Build
  run: cargo tauri build
```

### 13.4 Windows CI

```yaml
# .github/workflows/ci-windows.yml
- name: Install Windows deps
  uses: lukka/run-vcpkg@v11
  with:
    vcpkgArguments: imgcore
- name: Build
  run: cargo tauri build
```

---

## 14. 附录:术语表

| 术语 | 含义 |
|------|------|
| **Batch** | 多个文件同一 preset 的批量处理任务 |
| **Preset** | 可复用的 DAG 处理流程,UUID 标识 |
| **AppState** | 整个应用的状态机,可序列化 |
| **LRU** | Least Recently Used 缓存淘汰策略 |
| **per-layer 并行** | DAG 同层节点用 rayon par_iter 并行 |
| **Smart debounce** | 滑块停止 100ms 后触发重算 |
| **Capability** | Tauri 权限控制(哪些 FS 操作允许) |
| **CancelToken** | 跨线程取消传播原语 |
| **ThumbnailSize** | 4 个尺寸(16/64/256/1024) |
| **Settings** | 应用设置(GPS key,默认参数,缓存大小等) |

---

## 文档元信息

- **状态**: 已批准
- **下一步**: 调用 writing-plans 创建实现计划
- **关联**: SP1 + SP2 已完成,SP4 依赖本 spec

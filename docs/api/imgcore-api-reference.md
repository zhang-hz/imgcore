# imgcore 后端 API v2 参考文档

> **版本**: 2.0  
> **最后更新**: 2026-07-26  
> **框架**: Tauri 2.0 (Rust backend + TypeScript frontend)  
> **通信模式**: JSON-RPC over Tauri `invoke` / `event`  

> [!WARNING]
> **已弃用（审计 F32，2026-08-02）**：本文档与代码现状存在多处矛盾
> （命令总数、`files.open_dialog`/`settings_get`/`pipeline_execute`/`preview_request`
> 等实现描述均已过时——文中"骨架实现/not_implemented/sleep 模拟"等表述不再反映
> 真实实现）。**权威参考请以 [commands.md](./commands.md)（58 个命令的注册清单、
> 签名与错误码）与 `crates/imgcore-tui/src/commands/` 源码为准**。本文档仅保留
> 概念性内容，矛盾之处以下文修正后的描述为准。

---

## 目录

1. [概念概述](#1-概念概述)
   - 1.1 三层架构
   - 1.2 IPC 通信模式
   - 1.3 REST-style 命名约定
   - 1.4 新旧命令映射
2. [快速入门](#2-快速入门)
   - 2.1 前提条件
   - 2.2 第一步：健康检测
   - 2.3 第二步：加载文件库
   - 2.4 第三步：获取算子列表
   - 2.5 第四步：构建管线
   - 2.6 第五步：执行与预览
3. [API 约定](#3-api-约定)
   - 3.1 命名规则
   - 3.2 认证与权限
   - 3.3 内容类型
   - 3.4 Tauri 命令注册
4. [错误处理](#4-错误处理)
   - 4.1 ApiError 结构
   - 4.2 完整错误码表
   - 4.3 客户端错误处理策略
5. [事件参考](#5-事件参考)
   - 5.1 AppEvent 枚举
   - 5.2 事件 Payload 详表
   - 5.3 事件触发时机
   - 5.4 订阅示例代码
6. [API 参考（逐个域）](#6-api-参考逐个域)
   - 6.1 `files.` — 文件管理（10 个命令）
   - 6.2 `operators.` — 算子/插件（3 个命令）
   - 6.3 `pipeline.` — DAG 管线（16 个命令）
   - 6.4 `groups.` — 文件分组（7 个命令）
   - 6.5 `presets.` — 管线预设（3 个命令）
   - 6.6 `batch.` — 批处理（7 个命令）
   - 6.7 `preview.` — 图像预览（3 个命令）
   - 6.8 `settings.` — 应用设置（2 个命令）
   - 6.9 `system.` — 系统状态（4 个命令）
7. [类型定义](#7-类型定义)
   - 7.1 核心类型
   - 7.2 后端类型
   - 7.3 前端 TypeScript 类型对照
8. [最佳实践](#8-最佳实践)
   - 8.1 推荐的数据流模式
   - 8.2 错误处理模式
   - 8.3 性能优化
   - 8.4 管线状态管理策略

---

## 1. 概念概述

### 1.1 三层架构

imgcore 采用经典的三层桌面应用架构：

```mermaid
graph TB
    subgraph "前端层 (TypeScript / React)"
        Store["状态管理 Store
(zustand / Pinia)"]
        UI["UI 组件
(Filmstrip / Preview / DAG Editor)"]
        API["API 适配层
(Tauri invoke wrapper)"]
    end

    subgraph "IPC 层 (Tauri 2.0)"
        Invoke["invoke (请求-响应)"]
        Event["event (推送)"]
    end

    subgraph "后端层 (Rust)"
        Cmd["命令处理器
(58 个 #[tauri::command])"]
        Domain["域服务层
(9 个域模块)"]
        Engine["引擎层
(imgcore-dag / imgcore-ops)"]
        State["状态管理层
(AppState + RwLock)"]
    end

    UI --> Store
    Store --> API
    API --> Invoke
    Invoke --> Cmd
    Event --> API
    Cmd --> Domain
    Domain --> Engine
    Domain --> State
```

**各层职责**:

| 层级 | 技术栈 | 职责 |
|------|--------|------|
| 前端层 | TypeScript, React, zustand | UI 渲染、用户交互、状态管理 |
| IPC 层 | Tauri 2.0 | 进程间通信（invoke + event） |
| 后端层 | Rust, tokio, imgcore-* crates | 业务逻辑、图像处理、数据持久化 |

### 1.2 IPC 通信模式

API v2 采用两种互补的通信模式：

```mermaid
sequenceDiagram
    participant Frontend as 前端
    participant IPC as Tauri IPC
    participant Backend as 后端

    Note over Frontend,Backend: 模式 A: invoke (请求-响应)
    Frontend->>IPC: invoke("files.list")
    IPC->>Backend: 序列化参数
    Backend->>IPC: 返回 ApiResult<T>
    IPC->>Frontend: 反序列化结果
    Note over Frontend: 正常流程

    Note over Frontend,Backend: 模式 B: event (推送)
    Backend->>IPC: emit("app_event", payload)
    IPC->>Frontend: 事件监听
    Note over Frontend: 后台异步通知
```

**模式 A (invoke)** — 用于所有请求-响应场景：
- 前端调用 `window.__TAURI_INTERNALS__.invoke("files.list")`
- 后端同步或异步处理后返回 `ApiResult<T>`
- 超时机制：默认 30 秒

**模式 B (event)** — 用于后端主动推送：
- 后端通过 `app_handle.emit("app_event", payload)` 触发
- 前端通过 `listen("app_event", callback)` 订阅
- 单通道多事件：通过 `kind` 字段区分事件类型

### 1.3 REST-style 命名约定

API v2 采用 `{domain}.{action}` 的 REST-style 命名模式：

```
{domain}.{action}  →  Rust 函数名: {domain}_{action}
                           ↓
                   Tauri invoke: "{domain}.{action}"
```

**命名规则**:
- **domain**: 小写单数名词（`files`, `operators`, `pipeline`, `groups`, `presets`, `batch`, `preview`, `settings`, `system`）
- **action**: 小写动词（`list`, `add`, `remove`, `read`, `get`, `set`, `start`, `cancel` 等）
- Rust 函数名使用下划线连接：`files_list`, `pipeline_add_node`
- Tauri 命令列表中注册为 `{domain}.{action}` 形式

**9 个域概览**:

| 域 | 命令数 | 职责 | 对应 GUI 组件 |
|----|--------|------|--------------|
| `files.` | 11 | 文件管理（增删改查 + 元数据） | Filmstrip, Preview, Info |
| `operators.` | 3 | 算子/插件注册与 Schema | PluginBrowser, ParameterPanel |
| `pipeline.` | 18 | DAG 管线构建与执行 | DAG Editor, PipelineToolbar |
| `groups.` | 7 | 文件分组管理 | GroupChips |
| `presets.` | 3 | 管线预设保存与加载 | BatchParams |
| `batch.` | 7 | 批处理调度与状态 | BatchControls, BatchProgress |
| `preview.` | 3 | 图像预览渲染 | PreviewCanvas |
| `settings.` | 2 | 应用设置 | SettingsDialog |
| `system.` | 4 | 系统健康与诊断 | TitleBar, StatusBar, DebugPanel |

### 1.4 新旧命令映射

旧版 22 个扁平命令全部废弃，替换为 58 个域分组命令（F32：以 `main.rs` 注册为准）：

| 旧命令（已废弃） | 新命令（v2） | 状态 |
|-----------------|-------------|------|
| `list_files` | `files.list` | 保留升级 |
| `add_files` | `files.add` | 保留升级 |
| `remove_files` | `files.remove` | 保留升级 |
| `read_file` | `files.read` | 保留升级 |
| `read_thumbnails` | `files.thumbnails` | 保留升级 |
| — | `files.metadata` | 新增 |
| — | `files.histogram` | 新增 |
| — | `files.set_rating` | 新增 |
| — | `files.set_tags` | 新增 |
| — | `files.open_dialog` | 新增 |
| — | `operators.list` | 新增 |
| — | `operators.categories` | 新增 |
| — | `operators.schema` | 新增 |
| — | `pipeline.get_graph` | 新增 |
| — | `pipeline.set_graph` | 新增 |
| — | `pipeline.save` | 新增 |
| — | `pipeline.load` | 新增 |
| — | `pipeline.add_node` | 新增 |
| — | `pipeline.remove_node` | 新增 |
| — | `pipeline.connect_nodes` | 新增 |
| — | `pipeline.disconnect_nodes` | 新增 |
| — | `pipeline.rename_node` | 新增 |
| — | `pipeline.copy_node` | 新增 |
| — | `pipeline.duplicate_node` | 新增 |
| — | `pipeline.toggle_node` | 新增 |
| `set_dag_param` (no-op) | `pipeline.set_params` | 修复 |
| — | `pipeline.get_params` | 新增 |
| — | `pipeline.execute` | 新增 |
| — | `pipeline.validate` | 新增 |
| `get_dag_state` (stub) | `pipeline.status` | 修复 |
| `get_error_log` (stub) | `pipeline.logs` | 修复 |
| `create_group` | `groups.create` | 保留升级 |
| `delete_group` | `groups.remove` | 保留升级 |
| `list_groups` | `groups.list` | 保留升级 |
| — | `groups.rename` | 新增 |
| `add_to_group` (stub) | `groups.add_files` | 修复 |
| — | `groups.remove_files` | 新增 |
| — | `groups.set_color` | 新增 |
| `save_preset` | `presets.save` | 保留升级 |
| `get_preset` | `presets.get` | 保留升级 |
| `list_presets` | `presets.list` | 保留升级 |
| `run_batch` | `batch.start` | 保留升级 |
| `run_batch_cancel` | `batch.cancel` | 保留升级 |
| — | `batch.pause` | 新增 |
| — | `batch.resume` | 新增 |
| `get_batch_state` (stub) | `batch.status` | 修复 |
| — | `batch.retry` | 新增 |
| — | `preview.request` | 新增 |
| — | `preview.status` | 新增 |
| — | `preview.cancel` | 新增 |
| `get_settings` | `settings.get` | 保留升级 |
| `set_settings` | `settings.set` | 保留升级 |
| — | `system.ping` | 新增 |
| — | `system.info` | 新增 |
| — | `system.diagnostics` | 新增 |
| `geocode_query` (stub) + `geocode_search` (stub) | `system.geocode` | 修复合并 |

---

## 2. 快速入门

### 2.1 前提条件

- Tauri 2.0 运行时已初始化
- 后端已启动（WebView 进程）
- 前端 `@tauri-apps/api` 已安装

### 2.2 第一步：健康检测

在应用启动时，首先检测后端连通性：

**TypeScript 调用**:
```typescript
import { invoke } from '@tauri-apps/api/core';

try {
  const result = await invoke('system.ping');
  // result: { status: "ok", version: "0.1.0", uptime_sec: 42 }
  console.log(`Backend v${result.version} connected, uptime: ${result.uptime_sec}s`);
} catch (error) {
  console.error('Backend unreachable:', error);
  // 显示连接断开指示器
}
```

**建议**: 前端每 5 秒轮询一次 `system.ping`，超时判定为断开。

### 2.3 第二步：加载文件库

```typescript
// 1. 打开文件对话框（选取图片）
const paths: string[] = await invoke('files.open_dialog', {
  req: {
    multiple: true,
    filters: [{ name: 'Images', extensions: ['arw', 'dng', 'jpg', 'png', 'tiff'] }]
  }
});
// F32：files.open_dialog 为真实实现（原生对话框 + 自动加入文件库并返回
// 新文件 ID）；参数以平铺形式传入（multiple），返回 Vec<Uuid>，见 6.1 节。
// 替代方案: 使用 @tauri-apps/plugin-dialog 直接调用

// 2. 导入文件到库
const entries = await invoke('files.add', { paths });

// 3. 列出库中所有文件
const files = await invoke('files.list');
// files: FileEntry[] — id, path, size, mtime, rating, tags

// 4. 批量获取缩略图
const thumbnails = await invoke('files.thumbnails', {
  fileIds: files.map(f => f.id),
  size: 'medium'
});
```

### 2.4 第三步：获取算子列表

```typescript
// 1. 获取所有算子
const operators = await invoke('operators.list');
// operators: OperatorDescriptor[] — 14 个内置算子

// 2. 获取分类信息（含色标）
const categories = await invoke('operators.categories');
// categories: OpCategoryDef[] — 7 个分类

// 3. 获取某个算子的完整 Schema
const schema = await invoke('operators.schema', {
  opId: 'builtin:exposure'
});
// schema: OperatorSchema — 参数定义 + 端口定义 + 参数分组
```

### 2.5 第四步：构建管线

```typescript
// 1. 添加节点
const node = await invoke('pipeline.add_node', {
  req: { opId: 'builtin:exposure', params: { ev: 0 } }
});
// node: { id: 1, op_id: "builtin:exposure" }

// 2. 添加第二个节点
const node2 = await invoke('pipeline.add_node', {
  req: { opId: 'builtin:tone_curve', params: null }
});

// 3. 连接节点
const edge = await invoke('pipeline.connect_nodes', {
  req: {
    sourceNode: node.id,
    sourcePort: 0,
    targetNode: node2.id,
    targetPort: 0
  }
});

// 4. 设置参数
await invoke('pipeline.set_params', {
  req: { nodeId: node.id, params: { ev: 1.5 } }
});

// 5. 获取参数（验证）
const params = await invoke('pipeline.get_params', { nodeId: node.id });
// params: { ev: 1.5 }

// 6. 验证图完整性
const validation = await invoke('pipeline.validate', { nodeId: null });
// validation: { valid: true, issues: [] }
```

### 2.6 第五步：执行与预览

```typescript
// 1. 请求预览渲染
const renderId = await invoke('preview.request', {
  req: { fileId: 'some-uuid', pipelineId: null }
});

// 2. 轮询渲染状态
const pollInterval = setInterval(async () => {
  const status = await invoke('preview.status', { renderId });
  if (status.state === 'done') {
    clearInterval(pollInterval);
    console.log('Preview ready:', status.imageId);
  } else if (status.state === 'error') {
    clearInterval(pollInterval);
    console.error('Preview failed:', status.error);
  }
}, 200);

// 3. 或监听预览更新事件
import { listen } from '@tauri-apps/api/event';
const unlisten = await listen('app_event', (event) => {
  if (event.payload.kind === 'preview_updated') {
    const { nodeId, imageId, status } = event.payload;
    // status: "recomputing" | "ok" | "error"
  }
});

// 4. 执行完整管线
const exec = await invoke('pipeline.execute');
// exec: { execution_id: "uuid" }
```

---

## 3. API 约定

### 3.1 命名规则

所有 API 调用遵循以下命名映射：

```
Tauri invoke 名称 = {domain}.{action}
Rust 函数名     = {domain}_{action}
```

**示例**:

| Tauri invoke | Rust 函数 | 说明 |
|-------------|-----------|------|
| `files.list` | `files_list` | 列出文件 |
| `pipeline.add_node` | `pipeline_add_node` | 添加节点 |
| `operators.schema` | `operators_schema` | 获取 Schema |
| `batch.start` | `batch_start` | 启动批处理 |

**Tauri 命令注册**（在 `main.rs` 中）:
```rust
tauri::generate_handler![
    // files. (11)
    files_list, files_add, files_remove, files_read,
    files_thumbnails, files_metadata, files_histogram,
    files_set_rating, files_set_tags, files_open_dialog,
    // operators. (3)
    operators_list, operators_categories, operators_schema,
    // ... (共 58 个命令，F32：以 main.rs 注册为准)
]
```

### 3.2 认证与权限

- **认证**: 无需认证。imgcore 是桌面应用，后端运行在本地进程中。
- **权限**: 无访问控制。所有 API 调用在当前用户上下文中执行。
- **文件系统**: 访问受操作系统文件权限控制，不是 API 层的责任。

### 3.3 内容类型

- **序列化格式**: JSON
- **字符编码**: UTF-8
- **Rust 端**: 所有类型实现 `serde::Serialize` / `serde::Deserialize`
- **TypeScript 端**: 类型定义在 `frontend/src/types/` 目录
- **二进制数据**: 通过 `SharedImage` 类型处理（base64 编码或引用传递）

### 3.4 Tauri 命令注册

所有 v2 命令在 `crates/imgcore-tui/src/main.rs` 中通过 `tauri::generate_handler!` 宏注册：

```rust
// 58 个命令完整列表（F32：files 11 / operators 3 / pipeline 18 / groups 7 /
// presets 3 / batch 7 / preview 3 / settings 2 / system 4，以 main.rs
// generate_handler 注册为准）
tauri::generate_handler![
    // files. (11)
    files_list, files_add, files_remove, files_read,
    files_thumbnails, files_metadata, files_histogram,
    files_set_rating, files_set_tags, files_open_dialog,
    // operators. (3)
    operators_list, operators_categories, operators_schema,
    // pipeline. (18)
    pipeline_save, pipeline_load,
    pipeline_add_node, pipeline_remove_node,
    pipeline_connect_nodes, pipeline_disconnect_nodes,
    pipeline_rename_node, pipeline_copy_node,
    pipeline_duplicate_node, pipeline_toggle_node,
    pipeline_set_params, pipeline_get_params,
    pipeline_execute, pipeline_validate,
    pipeline_status, pipeline_logs, pipeline_get_graph, pipeline_set_graph,
    // groups. (7)
    groups_list, groups_create, groups_remove, groups_rename,
    groups_add_files, groups_remove_files, groups_set_color,
    // presets. (3)
    presets_list, presets_get, presets_save,
    // batch. (7)
    batch_start, batch_cancel, batch_pause, batch_resume,
    batch_status, batch_retry, batch_params,
    // preview. (3)
    preview_request, preview_status, preview_cancel,
    // settings. (2)
    settings_get, settings_set,
    // system. (4)
    system_ping, system_info, system_diagnostics, system_geocode,
]
```

**注意（F32 修正）**: `pipeline.get_graph` / `pipeline.set_graph` 与 `settings_set` 均已注册实现——分别对应 `pipeline_get_graph` / `pipeline_set_graph` 与 `settings_set`（`settings_set` 合并写入 `AppState.settings` 并持久化、发射 `SettingsChanged` 事件）。

---

## 4. 错误处理

### 4.1 ApiError 结构

所有命令返回 `ApiResult<T>`，失败时返回统一的 `ApiError`：

```rust
// crates/imgcore-tui/src/error.rs
pub struct ApiError {
    pub code: String,                 // 机器可读的错误码
    pub message: String,              // 人类可读的错误描述
    pub details: Option<serde_json::Value>,  // 可选的额外信息
}

pub type ApiResult<T> = Result<T, ApiError>;
```

**辅助宏**:
```rust
api_err!("file_not_found", "file x not found")
// 展开: ApiError::new("file_not_found", "file x not found")
```

**前端接收** (TypeScript):
```typescript
try {
  const result = await invoke('files.read', { fileId });
} catch (error) {
  // error: { code: string, message: string, details?: unknown }
  if (error.code === 'file_not_found') {
    // 显示文件不存在的提示
  } else if (error.code === 'decode_error') {
    // 显示解码失败的提示
  }
}
```

### 4.2 完整错误码表

| 错误码 | 所属域 | 含义 | HTTP 类比 |
|--------|--------|------|:---------:|
| `file_not_found` | files | 文件 ID 不存在 | 404 |
| `decode_error` | files | 图像解码失败 | 422 |
| `unsupported_format` | files | 不支持的格式 | 415 |
| `duplicate` | files | 文件已在库中 | 409 |
| `io_error` | files | IO 操作失败 | 500 |
| `metadata_error` | files | 元数据解析失败 | 422 |
| `invalid_rating` | files | 评分不在 1-5 范围 | 422 |
| `generate_error` | files | 缩略图生成失败 | 500 |
| `invalid_param` | files | 参数无效（如缩略图尺寸） | 422 |
| `operator_not_found` | operators | 算子 ID 不存在 | 404 |
| `node_not_found` | pipeline | 节点 ID 不存在 | 404 |
| `no_active_pipeline` | pipeline | 没有活跃管线 | 422 |
| `graph_empty` | pipeline | 管线为空 | 422 |
| `graph_invalid` | pipeline | 管线图不合法 | 422 |
| `incompatible_ports` | pipeline | 端口类型不兼容 | 422 |
| `would_create_cycle` | pipeline | 会导致循环依赖 | 422 |
| `duplicate_edge` | pipeline | 连线已存在 | 409 |
| `edge_not_found` | pipeline | 连线不存在 | 404 |
| `invalid_graph` | pipeline | 反序列化失败 | 422 |
| `serialize_error` | pipeline | 序列化失败 | 500 |
| `group_not_found` | groups | 分组 ID 不存在 | 404 |
| `create_failed` | groups | 创建分组失败 | 500 |
| `preset_not_found` | presets | 预设 ID 不存在 | 404 |
| `batch_not_found` | batch | 批处理 ID 不存在 | 404 |
| `batch_already_running` | batch | 批处理已在进行 | 409 |
| `no_files` | batch | 没有指定文件 | 422 |
| `not_failed` | batch | 文件不处于失败状态 | 422 |
| `batch_error` | batch | 批处理运行错误 | 500 |
| `render_not_found` | preview | 渲染 ID 不存在 | 404 |
| `not_found` | pipeline/presets | 通用未找到 | 404 |
| `internal_error` | 通用 | 内部错误 | 500 |
| `not_implemented` | 通用 | 功能未实现（当前仅 `system.geocode` 在未配置 GPS key 时使用） | 501 |

### 4.3 客户端错误处理策略

**推荐的前端错误处理模式**:

```typescript
// 通用的 invoke 包装器
async function safeInvoke<T>(command: string, args?: unknown): Promise<T | null> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    const apiError = error as { code: string; message: string; details?: unknown };

    switch (apiError.code) {
      case 'not_implemented':
        console.warn(`[API] ${command} not implemented yet`);
        return null; // 未实现功能静默降级（F32：仅 system.geocode 未配置 key 时触发）
      case 'file_not_found':
      case 'node_not_found':
        // 通知用户刷新列表
        break;
      case 'no_active_pipeline':
      case 'graph_empty':
        // 降级到空状态
        break;
      default:
        // 上报错误
        console.error(`[API] ${command} failed:`, apiError);
    }
    return null;
  }
}
```

**降级策略一览**:

| 错误码 | 降级行为 |
|--------|----------|
| `not_implemented` | 静默降级（当前仅 `system.geocode` 未配置 key 时触发，F32） |
| `file_not_found` | 移除失效条目，提示刷新 |
| `no_active_pipeline` / `graph_empty` | 显示空状态提示 |
| `duplicate` | 跳过重复项 |

---

## 5. 事件参考

### 5.1 AppEvent 枚举

所有后端推送事件通过单通道 `app_event` 下发，使用 Serde 标签联合体（tagged enum）区分事件类型。

**Rust 定义** (`crates/imgcore-tui/src/events.rs`):
```rust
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
```

**TypeScript 类型** (`frontend/src/types/events.ts`):
```typescript
export type AppEventKind =
  | 'batch_progress'
  | 'preview_updated'
  | 'thumbnail_ready'
  | 'log_error'
  | 'state_changed'
  | 'settings_changed';

export type AppEvent =
  | BatchProgressEvent
  | PreviewUpdatedEvent
  | ThumbnailReadyEvent
  | LogErrorEvent
  | StateChangedEvent
  | SettingsChangedEvent;
```

### 5.2 事件 Payload 详表

#### `batch_progress` — 批处理进度更新

| 字段 | 类型 | 说明 |
|------|------|------|
| `kind` | `"batch_progress"` | 事件类型标识 |
| `batch_id` | `string` (Uuid) | 批处理会话 ID |
| `state` | `string` | 批处理状态：`"running"` / `"paused"` / `"completed"` / `"cancelled"` |
| `done` | `number` | 已完成文件数 |
| `total` | `number` | 总文件数 |
| `success` | `number` | 成功处理数 |
| `failed` | `number` | 失败数 |
| `current_file` | `string` | null | 当前处理文件名 |
| `stages` | `StageInfo[]` | 各处理阶段的进度 |
| `elapsed_sec` | `number` | 已用时间（秒） |
| `eta_sec` | `number` | null | 预估剩余时间（秒） |

**StageInfo**:
| 字段 | 类型 | 说明 |
|------|------|------|
| `name` | `string` | 阶段名称 |
| `state` | `string` | 状态：`"pending"` / `"running"` / `"done"` / `"skipped"` |
| `progress` | `number` | 进度（0.0 ~ 1.0） |

#### `preview_updated` — 预览渲染更新

| 字段 | 类型 | 说明 |
|------|------|------|
| `kind` | `"preview_updated"` | 事件类型标识 |
| `node_id` | `string` (Uuid) | 触发渲染的节点 ID（nil 表示全图） |
| `image_id` | `string` (Uuid) | 更新的图像 ID |
| `status` | `string` | 状态：`"recomputing"` / `"ok"` / `"error"` |
| `image_url` | `string` | null | 渲染结果 URL（可为 null） |

#### `thumbnail_ready` — 缩略图生成完成

| 字段 | 类型 | 说明 |
|------|------|------|
| `kind` | `"thumbnail_ready"` | 事件类型标识 |
| `file_id` | `string` (Uuid) | 文件 ID |
| `size` | `string` | 缩略图尺寸：`"tiny"` / `"small"` / `"medium"` / `"large"` |
| `image_id` | `string` (Uuid) | 生成的图像资源 ID |

#### `log_error` — 错误日志

| 字段 | 类型 | 说明 |
|------|------|------|
| `kind` | `"log_error"` | 事件类型标识 |
| `file_id` | `string` (Uuid) | null | 关联文件 ID（可选） |
| `error` | `string` | 错误消息 |
| `severity` | `string` | 严重级别：`"warning"` / `"error"` / `"fatal"` |
| `timestamp` | `number` | Unix 时间戳 |

#### `state_changed` — 状态变更通知

| 字段 | 类型 | 说明 |
|------|------|------|
| `kind` | `"state_changed"` | 事件类型标识 |
| `state_kind` | `string` | 状态类别：`"batch"` / `"library"` / `"pipeline"` |

#### `settings_changed` — 设置已保存

无 payload 字段，仅 `kind: "settings_changed"`。

### 5.3 事件触发时机

| 事件 | 触发条件 | 频率 | 发射源 |
|------|---------|------|--------|
| `batch_progress` | 每完成一个文件 / 暂停 / 完成 / 出错 | 每秒数次 | BatchScheduler |
| `preview_updated` | DAG 执行开始 / 完成 / 出错 | 每次执行 | DAG Executor / Preview |
| `thumbnail_ready` | 后台缩略图生成完成 | 按需 | ThumbnailGenerator |
| `log_error` | 任一处发生错误 | 按需 | 全局 ErrorHandler |
| `state_changed` | 文件库/预设/管线持久化完成 | 按需 | StatePersister |
| `settings_changed` | 设置保存完成 | 每次保存 | SettingsSetter |

### 5.4 订阅示例代码

**TypeScript 端**:
```typescript
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

let unlisten: UnlistenFn | null = null;

async function subscribeToEvents() {
  unlisten = await listen<AppEvent>('app_event', (event) => {
    const payload = event.payload;

    switch (payload.kind) {
      case 'batch_progress': {
        const { batchId, done, total, currentFile, elapsedSec, etaSec } = payload;
        updateProgressBar(done / total);
        updateStatusText(`Processing: ${currentFile} (${elapsedSec}s elapsed)`);
        if (etaSec) updateEta(`${etaSec}s remaining`);
        break;
      }
      case 'preview_updated': {
        const { nodeId, imageId, status, imageUrl } = payload;
        if (status === 'recomputing') {
          showLoadingSpinner(nodeId);
        } else if (status === 'ok') {
          displayImage(imageId, imageUrl);
        } else if (status === 'error') {
          showErrorToast(nodeId);
        }
        break;
      }
      case 'thumbnail_ready': {
        const { fileId, size, imageId } = payload;
        updateThumbnailCache(fileId, size, imageId);
        break;
      }
      case 'log_error': {
        const { fileId, error, severity } = payload;
        if (severity === 'error' || severity === 'fatal') {
          showErrorNotification(error);
        }
        console.error(`[${severity}]`, error, fileId);
        break;
      }
      case 'state_changed': {
        refreshStore(payload.stateKind);
        break;
      }
      case 'settings_changed': {
        reloadSettings();
        break;
      }
    }
  });
}

// 取消订阅
function unsubscribe() {
  if (unlisten) {
    unlisten();
    unlisten = null;
  }
}
```

---

## 6. API 参考（逐个域）

每个命令遵循以下文档结构：

- **Declaration**: Rust 函数签名
- **Parameters**: 参数的完整表格
- **Return Value**: 返回类型及字段表
- **Errors**: 可能返回的错误码
- **Discussion**: 设计原理、使用场景、性能注意事项
- **Example**: JSON 请求/响应示例
- **See Also**: 相关命令

---

### 6.1 `files.` — 文件管理（10 个命令）

文件管理域负责照片库的 CRUD 操作、元数据查询、缩略图生成和评级/标签管理。所有文件操作基于内存索引库（`FileLibrary`），实际文件系统操作按需执行。

---

#### `files.list` — 列出文件库所有文件

列出当前文件库中的所有文件条目。返回空数组 `[]` 而不是错误。

**Declaration**:
```rust
pub async fn files_list(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<FileEntry>>
```

**Parameters**: 无

**Return Value — `Vec<FileEntry>`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | `Uuid` | 文件唯一标识 |
| `path` | `PathBuf` | 文件系统路径 |
| `size` | `u64` | 文件大小（字节） |
| `mtime` | `i64` | 修改时间（Unix 时间戳） |
| `rating` | `Option<i8>` | 用户评分（1-5 星），`None` 表示未评级 |
| `tags` | `Vec<String>` | 用户自定义标签列表 |

**Errors**: 无（空库返回 `[]`）

**Discussion**:
- 返回的是当前会话的内存索引，不涉及文件系统扫描。
- `rating` 和 `tags` 字段在 v2 中新增，旧版 `FileEntry` 不包含这些字段。
- 推荐在应用启动时调用一次，然后通过事件监听变化。

**Example**:
```json
// Request: (no parameters)
{}
```
```json
// Response:
[
  {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "path": "/photos/DSC00001.ARW",
    "size": 24576000,
    "mtime": 1721385600,
    "rating": 4,
    "tags": ["landscape", "favorite"]
  }
]
```

**See Also**: `files.add`, `files.remove`, `files.metadata`

---

#### `files.add` — 添加文件到库

将文件路径导入文件库并创建索引条目。

**Declaration**:
```rust
pub async fn files_add(
    paths: Vec<String>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Vec<FileEntry>>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `paths` | `Vec<String>` | 是 | 文件系统路径列表 |

**Return Value — `Vec<FileEntry>`**: 新创建的 `FileEntry` 列表（与 `files.list` 相同的字段）。

**Errors**（F32 修正）:

| 错误码 | 条件 |
|--------|------|
| `file_not_found` | 路径不存在 |
| `unsupported_format` | 格式不受支持 |
| `duplicate` | 文件已在库中 |
| `save_error` | 持久化失败 |

**Discussion**（F32 修正）:
- **真实实现**：存在性校验 + `canonicalize` + canonical 路径去重（F14）；
  `size`/`mtime` 取真实文件系统值，成功后持久化（`save()`）。
- 导入后经事件流触发缩略图后台生成。

**Example**:
```json
// Request:
{ "paths": ["/photos/DSC00001.ARW", "/photos/DSC00002.ARW"] }
```
```json
// Response:
[
  { "id": "550e8400-...", "path": "/photos/DSC00001.ARW", "size": 0, "mtime": 1721385600, "rating": null, "tags": [] }
]
```

**See Also**: `files.open_dialog`, `files.list`, `files.remove`

---

#### `files.remove` — 从库移除文件

删除文件库中的索引条目，同时从所有分组中移除。

**Declaration**:
```rust
pub async fn files_remove(
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `file_ids` | `Vec<Uuid>` | 是 | 要删除的文件 ID 列表 |

**Return Value**: `()`（空值）

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `file_not_found` | 文件 ID 不存在（当前实现静默跳过不存在的 ID） |

**Discussion**:
- 只删除库索引，不删除源文件。
- 会自动从所有 `FileGroup` 中移除该文件的关联。
- 建议在删除前通过 `files.list` 确认 ID 有效。

**Example**:
```json
// Request:
{ "file_ids": ["550e8400-e29b-41d4-a716-446655440000"] }
```
```json
// Response:
null
```

**See Also**: `files.list`, `files.add`

---

#### `files.read` — 读取图像数据与元数据

加载原始图像文件，返回解码后的图像数据和元数据包。

**Declaration**:
```rust
pub async fn files_read(
    file_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<(SharedImage, MetaDataBag)>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `file_id` | `Uuid` | 是 | 要读取的文件 ID |

**Return Value — `(SharedImage, MetaDataBag)`**:
- `SharedImage`: 解码后的图像数据（通过 serde 序列化传输，可能为 base64 编码）
- `MetaDataBag`: 元数据包（包含 EXIF、GPS 等元数据）

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `file_not_found` | 文件 ID 不存在 |
| `decode_error` | 图像解码失败 |
| `io_error` | IO 错误 |

**Discussion**:
- 这是重量级操作：解码原始图像文件（ARW、DNG 等）需要大量计算资源。
- 建议仅在用户选中文件进行详细编辑时调用，缩略图场景使用 `files.thumbnails`。
- `SharedImage` 传输大图像时可能使用 blob URL 引用而非全量 base64。
- 返回的元数据可通过 `files.metadata` 单独查询。

**Example**:
```json
// Request:
{ "file_id": "550e8400-e29b-41d4-a716-446655440000" }
```
```json
// Response:
[
  { /* SharedImage — 图像数据 */ },
  { /* MetaDataBag — 元数据包 */ }
]
```

**See Also**: `files.thumbnails`, `files.metadata`

---

#### `files.thumbnails` — 批量读取缩略图

批量生成并返回缩略图，支持四种预设尺寸。

**Declaration**:
```rust
pub async fn files_thumbnails(
    file_ids: Vec<Uuid>,
    size: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Vec<SharedImage>>
```

**Parameters**:

| 参数 | 类型 | 必需 | 默认值 | 说明 |
|------|------|:----:|:------:|------|
| `file_ids` | `Vec<Uuid>` | 是 | — | 文件 ID 列表 |
| `size` | `String` | 是 | — | 缩略图尺寸：`"tiny"` (16px) / `"small"` (64px) / `"medium"` (256px) / `"large"` (1024px) |

**Return Value — `Vec<SharedImage>`**: 对应文件顺序的缩略图列表。

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `file_not_found` | 任意文件 ID 不存在（整个请求失败） |
| `generate_error` | 缩略图生成失败 |
| `invalid_param` | `size` 参数值无效 |

**Discussion**:
- 使用 `ThumbnailGenerator` 缓存，相同文件+尺寸的二次调用直接从缓存读取。
- 推荐尺寸：Filmstrip 列表用 `"small"`，Gallery 网格用 `"medium"`，大图预览用 `"large"`。
- 缩略图生成在首调用时同步完成，后台 `thumbnail_ready` 事件可用于缓存预热。

**Example**:
```json
// Request:
{
  "file_ids": ["550e8400-...", "660e8400-..."],
  "size": "medium"
}
```
```json
// Response:
[ /* SharedImage[], 对应每个文件的缩略图 */ ]
```

**See Also**: `files.read`, `ThumbnailReady` event

---

#### `files.metadata` — 获取完整文件元数据

获取文件的详细信息，包括路径、尺寸、EXIF、评级、标签和 GPS 坐标。

**Declaration**:
```rust
pub async fn files_metadata(
    file_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<FileMetadataResponse>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `file_id` | `Uuid` | 是 | 文件 ID |

**Return Value — `FileMetadataResponse`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `file_id` | `Uuid` | 文件 ID |
| `path` | `String` | 文件路径 |
| `size` | `u64` | 文件大小（字节） |
| `mtime` | `i64` | 修改时间 |
| `image_info` | `Option<ImageInfoResponse>` | 图像信息（F32：真实解析） |
| `exif` | `ExifSummary` | EXIF 摘要（F32：真实解析，无数据字段为 `None`） |
| `rating` | `Option<i8>` | 用户评分 |
| `tags` | `Vec<String>` | 用户标签 |
| `gps` | `Option<GpsCoordResponse>` | GPS 坐标（F32：真实解析） |

**ImageInfoResponse**:
| 字段 | 类型 | 说明 |
|------|------|------|
| `width` | `u32` | 图像宽度 |
| `height` | `u32` | 图像高度 |
| `format` | `String` | 文件格式（如 `"ARW"`, `"DNG"`, `"JPEG"`） |
| `bit_depth` | `u8` | 位深度 |
| `color_space` | `String` | 色彩空间（如 `"sRGB"`, `"AdobeRGB"`） |

**ExifSummary**（所有字段为 `Option`，当前均为 `None`）：

| 字段 | 类型 | 说明 |
|------|------|------|
| `camera_make` | `Option<String>` | 相机品牌 |
| `camera_model` | `Option<String>` | 相机型号 |
| `lens` | `Option<String>` | 镜头信息 |
| `focal_length` | `Option<String>` | 焦距（如 `"50mm"`） |
| `aperture` | `Option<String>` | 光圈（如 `"f/2.8"`） |
| `shutter_speed` | `Option<String>` | 快门速度（如 `"1/125s"`） |
| `iso` | `Option<u32>` | ISO 感光度 |
| `date_taken` | `Option<i64>` | 拍摄时间 |

**GpsCoordResponse**:
| 字段 | 类型 | 说明 |
|------|------|------|
| `latitude` | `f64` | 纬度 |
| `longitude` | `f64` | 经度 |
| `altitude` | `Option<f64>` | 海拔 |

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `file_not_found` | 文件 ID 不存在 |
| `metadata_error` | 元数据解析失败 |

**Discussion**（F32 修正）:
- **真实实现**：`metadata_for_id` 在 `spawn_blocking` 内实时读取文件系统元数据并
  解析 EXIF / GPS / 图像信息（`imgcore-meta`），不再是全 `None` 骨架；
  无对应数据的字段仍为 `None`，前端需处理空值。
- `rating` 和 `tags` 字段来自 `FileEntry` 的运行时数据，是即时生效的。

**Example**:
```json
// Request:
{ "file_id": "550e8400-e29b-41d4-a716-446655440000" }
```
```json
// Response:
{
  "file_id": "550e8400-...",
  "path": "/photos/DSC00001.ARW",
  "size": 24576000,
  "mtime": 1721385600,
  "image_info": null,
  "exif": {
    "camera_make": null,
    "camera_model": null,
    "lens": null,
    "focal_length": null,
    "aperture": null,
    "shutter_speed": null,
    "iso": null,
    "date_taken": null
  },
  "rating": 4,
  "tags": ["landscape"],
  "gps": null
}
```

**See Also**: `files.list`, `files.histogram`, `files.set_rating`, `files.set_tags`

---

#### `files.histogram` — 获取 RGB 直方图

计算并返回图像的 RGB 通道直方图数据。

**Declaration**:
```rust
pub async fn files_histogram(
    file_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<HistogramResponse>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `file_id` | `Uuid` | 是 | 文件 ID |

**Return Value — `HistogramResponse`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `r` | `Vec<u32>` | 红色通道直方图 |
| `g` | `Vec<u32>` | 绿色通道直方图 |
| `b` | `Vec<u32>` | 蓝色通道直方图 |
| `luminance` | `Vec<u32>` | 亮度通道直方图 |
| `bins` | `u32` | 柱数（固定 256） |

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `file_not_found` | 文件 ID 不存在 |

**Discussion**（F32 修正）:
- **真实实现**：通过 `histogram_for_id` 计算真实直方图，`bins` 参数已实现
  （范围校验 `[16, 1024]`，默认 256），不再返回全零数据。
- 直方图数据通常用于 Info 面板的迷你图表显示（约 60px 高度）。

**Example**:
```json
// Request:
{ "file_id": "550e8400-e29b-41d4-a716-446655440000" }
```
```json
// Response:
{
  "r": [0, 0, 0, /* ... 256 zeros ... */],
  "g": [0, 0, 0, /* ... */],
  "b": [0, 0, 0, /* ... */],
  "luminance": [0, 0, 0, /* ... */],
  "bins": 256
}
```

**See Also**: `files.metadata`, `files.read`

---

#### `files.set_rating` — 设置文件评级与颜色标签

为文件设置 1-5 星评级和/或颜色标签。

**Declaration**:
```rust
pub async fn files_set_rating(
    req: SetRatingRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters — `SetRatingRequest`**:

| 字段 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `file_id` | `Uuid` | 是 | 文件 ID |
| `rating` | `Option<i8>` | 否 | 评分数 1-5，`None` 表示清除评级 |
| `color_label` | `Option<String>` | 否 | 颜色标签：`"red"` / `"yellow"` / `"green"` / `"blue"` / `"purple"` |

**Return Value**: `()`

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `file_not_found` | 文件 ID 不存在 |
| `invalid_rating` | `rating` 不在 1-5 范围内 |

**Discussion**:
- `rating` 和 `color_label` 独立存储，可以单独设置或同时设置。
- 评级存储在运行时 `FileEntry.rating` 中，持久化由 `AppState` 管理。
- 颜色标签当前在 `FileEntry` 结构中未直接定义，`color_label` 的持久化需在正式实现中确认。

**Example**:
```json
// Request:
{
  "req": {
    "file_id": "550e8400-e29b-41d4-a716-446655440000",
    "rating": 5,
    "color_label": "red"
  }
}
```
```json
// Response:
null
```

**See Also**: `files.set_tags`, `files.metadata`

---

#### `files.set_tags` — 设置文件标签

替换文件的全部标签列表（非增量更新，会覆盖已有标签）。

**Declaration**:
```rust
pub async fn files_set_tags(
    req: SetTagsRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters — `SetTagsRequest`**:

| 字段 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `file_id` | `Uuid` | 是 | 文件 ID |
| `tags` | `Vec<String>` | 是 | 标签列表（替换全部） |

**Return Value**: `()`

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `file_not_found` | 文件 ID 不存在 |

**Discussion**:
- **重要**: 此操作替换全部标签，不是增量添加。如果需要增量添加/删除，前端需先读取当前标签再合并。
- 标签存储在 `FileEntry.tags` 中，与 `rating` 同级。
- 空数组 `[]` 会清除所有标签。

**Example**:
```json
// Request:
{
  "req": {
    "file_id": "550e8400-e29b-41d4-a716-446655440000",
    "tags": ["landscape", "hdr", "favorite"]
  }
}
```
```json
// Response:
null
```

**See Also**: `files.set_rating`, `files.metadata`, `files.list`

---

#### `files.open_dialog` — 打开系统文件选择对话框

通过操作系统原生文件对话框选择图片文件。

**Declaration**:
```rust
pub async fn files_open_dialog(
    _req: OpenDialogRequest,
) -> ApiResult<Vec<String>>
```

**Parameters — 平铺参数（F32 修正，与注册签名一致）**:

| 字段 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `multiple` | `Option<bool>` | 否 | 是否允许多选（默认 `true`） |

**Return Value — `Vec<Uuid>`**: 新加入文件库的文件 ID 列表（用户取消对话框时返回空数组，非错误）。选中的路径经 `add_path_to_library` 直接加入文件库并去重。

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `internal_error` | 对话框任务失败或路径转换失败 |

**Discussion**（F32 修正）:
- **真实实现**：通过 Tauri 2.0 内置 `app.dialog()`（tauri-plugin-dialog）打开
  原生系统文件选择对话框，过滤器固定为图片扩展名
  （`png/jpg/jpeg/tiff/webp/raw/arw/cr2/dng/jxl/avif/heif`），不再返回
  `not_implemented`。
- 对话框为原生阻塞式；WebDriver 无法驱动原生窗口，E2E 仅断言
  `dialog_opened` 日志（见 commands.md 中的说明）。

**Example**:
```json
// Request:
{ "multiple": true }
```
```json
// Response:
["3f2a1c9e-...", "7b6d4e2a-..."]
```

**See Also**: `files.add`

---

### 6.2 `operators.` — 算子/插件（3 个命令）

算子域提供图像处理算子的注册信息查询。所有算子注册在 `OpRegistry` 中，当前有 14 个内置算子。

---

#### `operators.list` — 获取算子列表

返回所有注册算子的描述信息列表。

**Declaration**:
```rust
pub async fn operators_list() -> ApiResult<Vec<OpDescriptor>>
```

**Parameters**: 无

**Return Value — `Vec<OpDescriptor>`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | `String` | 算子唯一标识（如 `"builtin:exposure"`） |
| `display_name` | `String` | 显示名称 |
| `description` | `String` | 功能描述 |
| `category` | `String` | 所属分类 |
| `icon` | `String` | 图标（Emoji 字符串） |
| `color` | `String` | 颜色（十六进制色值） |
| `tags` | `Vec<String>` | 标签列表 |
| `version` | `String` | 版本号（当前均为 `"1.0.0"`） |
| `is_builtin` | `bool` | 是否为内置算子（当前均为 `true`） |

**14 个内置算子一览**:

| ID | 名称 | 分类 | 色标 | 图标 |
|----|------|------|------|------|
| `builtin:raw_input` | Image Input | Input | `#ef4444` | 📷 |
| `builtin:transform` | Transform | Transform | `#06b6d4` | 🔄 |
| `builtin:colorspace` | Color Space | Color | `#8b5cf6` | 🎨 |
| `builtin:lut3d` | 3D LUT | Color | `#ec4899` | 🧊 |
| `builtin:lens_correct` | Lens Correction | Correct | `#6366f1` | 🔍 |
| `builtin:ai_denoise` | AI Denoise | Enhance | `#a855f7` | ✨ |
| `builtin:exif_rw` | EXIF Editor | Metadata | `#3b82f6` | 🏷️ |
| `builtin:gps_set` | GPS Set | Metadata | `#10b981` | 📍 |
| `builtin:time_shift` | Time Shift | Metadata | `#f59e0b` | ⏰ |
| `builtin:heif_encoder` | HEIF Export | Export | `#14b8a6` | 🖼️ |
| `builtin:jxl_encoder` | JXL Export | Export | `#f97316` | 🖼️ |
| `builtin:avif_encoder` | AVIF Export | Export | `#22c55e` | 🖼️ |
| `builtin:tiff_encoder` | TIFF Export | Export | `#64748b` | 🖼️ |
| `builtin:png_encoder` | PNG Export | Export | `#0ea5e9` | 🖼️ |

**Errors**: 无

**Discussion**:
- `operators.list` 是 PluginBrowser 组件的主要数据源。
- 所有算子目前都是内置的（`is_builtin: true`），插件系统将在未来版本引入。
- 算子的颜色值可用于 DAG 编辑器中节点的色标显示。

**Example**:
```json
// Request: {}
```
```json
// Response:
[
  {
    "id": "builtin:exposure",
    "display_name": "Exposure",
    "description": "Adjust overall brightness",
    "category": "Enhance",
    "icon": "✨",
    "color": "#a855f7",
    "tags": ["basic", "tone"],
    "version": "1.0.0",
    "is_builtin": true
  }
  // ... 共 14 个算子
]
```

**See Also**: `operators.categories`, `operators.schema`

---

#### `operators.categories` — 获取算子分类列表

返回所有算子分类的定义，包括每个分类的色标和算子计数。

**Declaration**:
```rust
pub async fn operators_categories() -> ApiResult<Vec<OpCategoryDef>>
```

**Parameters**: 无

**Return Value — `Vec<OpCategoryDef>`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | `String` | 分类标识（如 `"input"`, `"transform"`） |
| `name` | `String` | 分类显示名（如 `"Input"`, `"Transform"`） |
| `color` | `String` | 分类色标（十六进制） |
| `count` | `usize` | 该分类下的算子数量 |

**7 个分类详解**:

| id | name | 色标 | 算子数 | 包含算子 |
|----|------|------|:------:|----------|
| `input` | Input | `#ef4444` | 1 | Image Input |
| `transform` | Transform | `#06b6d4` | 1 | Transform |
| `color` | Color | `#8b5cf6` | 2 | Color Space, 3D LUT |
| `correct` | Correct | `#6366f1` | 1 | Lens Correction |
| `enhance` | Enhance | `#a855f7` | 1 | AI Denoise |
| `metadata` | Metadata | `#3b82f6` | 3 | EXIF Editor, GPS Set, Time Shift |
| `export` | Export | `#14b8a6` | 5 | HEIF/JXL/AVIF/TIFF/PNG Export |

**Errors**: 无

**Discussion**:
- 分类色标用于 PluginBrowser 的过滤标签和 DAG 编辑器中节点的装饰色点（5x5px）。
- 颜色值已预定义为一致的色板，前端不应覆盖。

**Example**:
```json
// Request: {}
```
```json
// Response:
[
  { "id": "input", "name": "Input", "color": "#ef4444", "count": 1 },
  { "id": "transform", "name": "Transform", "color": "#06b6d4", "count": 1 },
  { "id": "color", "name": "Color", "color": "#8b5cf6", "count": 2 },
  { "id": "correct", "name": "Correct", "color": "#6366f1", "count": 1 },
  { "id": "enhance", "name": "Enhance", "color": "#a855f7", "count": 1 },
  { "id": "metadata", "name": "Metadata", "color": "#3b82f6", "count": 3 },
  { "id": "export", "name": "Export", "color": "#14b8a6", "count": 5 }
]
```

**See Also**: `operators.list`, `operators.schema`

---

#### `operators.schema` — 获取算子 JSON Schema

获取算子的完整 Schema 定义，包括参数控件定义、端口定义和参数分组。此接口直接驱动 ParameterPanel 组件的 14 种 Widget 渲染。

**Declaration**:
```rust
pub async fn operators_schema(op_id: String) -> ApiResult<OperatorSchema>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `op_id` | `String` | 是 | 算子 ID（如 `"builtin:exposure"`） |

**Return Value — `OperatorSchema`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `op_id` | `String` | 算子 ID |
| `display_name` | `String` | 显示名称 |
| `description` | `String` | 功能描述 |
| `icon` | `String` | 图标（Emoji） |
| `color` | `String` | 算子色标 |
| `tags` | `Vec<String>` | 标签列表 |
| `inputs` | `Vec<PortDef>` | 输入端口定义 |
| `outputs` | `Vec<PortDef>` | 输出端口定义 |
| `parameters` | `Vec<ParamDef>` | 参数定义（驱动 Widget 渲染） |
| `groups` | `Vec<ParamGroupDef>` | 参数分组定义 |

**PortDef**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | `String` | 端口标识（如 `"input"`, `"output"`） |
| `name` | `String` | 端口显示名（如 `"Image"`） |
| `data_type` | `String` | 数据类型：`"image"` / `"mask"` / `"metadata"` |
| `required` | `bool` | 是否必须连接 |

**ParamDef**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `key` | `String` | 参数键名（如 `"ev"`） |
| `label` | `String` | 参数显示标签 |
| `description` | `Option<String>` | 参数描述 |
| `widget` | `String` | Widget 类型：`"Slider"` / `"Number"` / `"Enum"` / `"Bool"` / `"Color"` / `"Curve"` / `"Path"` |
| `default` | `serde_json::Value` | 默认值 |
| `min` | `Option<f64>` | 最小值 |
| `max` | `Option<f64>` | 最大值 |
| `step` | `Option<f64>` | 步长 |
| `unit` | `Option<String>` | 单位（如 `"EV"`, `"px"`, `"K"`） |
| `enum_values` | `Option<Vec<String>>` | 枚举值列表（当 widget 为 `"Enum"` 时） |
| `enum_labels` | `Option<Vec<String>>` | 枚举值显示标签 |
| `group` | `String` | 所属参数分组 |

**ParamGroupDef**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `name` | `String` | 分组名称（如 `"Basic"`, `"Advanced"`） |
| `collapsed` | `bool` | 是否默认折叠 |

**支持 Widget 类型与前端控件映射**:

| Widget 类型 | 前端控件 | 适用场景 | 示例 |
|------------|---------|----------|------|
| `Slider` | 滑块 | 连续数值调节 | Exposure.ev |
| `Number` | 数字输入框 | 精确数值输入 | Crop.x, Levels.black_point |
| `Enum` | 下拉选择 | 枚举选项 | Output.format, ColorSpace.from |
| `Bool` | 开关/勾选框 | 布尔值 | Crop.flip_h |
| `Color` | 颜色选择器 | 色彩参数（未来） | — |
| `Curve` | 曲线编辑器 | 色调曲线 | ToneCurve.curve |
| `Path` | 路径选择 | 文件/目录选择 | Input.source, Output.destination |

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `operator_not_found` | 算子 ID 不存在 |

**Discussion**（F32 修正）:
- **真实实现**：全部内置算子（input/output/exposure/tone_curve/levels/
  color_space/contrast/crop_rotate_flip/white_balance/metadata 等，注册于
  `imgcore-ops-builtin::registry`）均有完整 JSON Schema；未知 `op_id` 返回
  `operator_not_found`。
- 设计规格中规划了 `WidgetKind` 枚举（Slider, Number, Enum, Bool, Color, Curve, Path）共 7 种 Widget，但实际代码使用 `String` 类型表示；前端经
  `widgetKindToParamType` 映射（'color'/'path' 分支保留但指向 TextWidget，F04）。
- 此接口是 ParameterPanel 零硬编码渲染的核心——前端不预设任何控件类型，完全由后端 Schema 驱动。
- 参数的分组能力（`groups` + `ParamDef.group`）在 Exposure 算子中只有一个 `"Basic"` 组，但设计上支持多组折叠展开。

**Example — Exposure 算子 Schema**:
```json
// Request:
{ "opId": "builtin:exposure" }
```
```json
// Response:
{
  "op_id": "builtin:exposure",
  "display_name": "Exposure",
  "description": "Adjust overall brightness",
  "icon": "✨",
  "color": "#a855f7",
  "tags": ["basic", "tone"],
  "inputs": [
    { "id": "input", "name": "Image", "data_type": "image", "required": true }
  ],
  "outputs": [
    { "id": "output", "name": "Image", "data_type": "image", "required": true }
  ],
  "parameters": [
    {
      "key": "ev",
      "label": "Exposure",
      "description": "Exposure compensation in EV steps",
      "widget": "Slider",
      "default": 0.0,
      "min": -5.0,
      "max": 5.0,
      "step": 0.01,
      "unit": "EV",
      "enum_values": null,
      "enum_labels": null,
      "group": "Basic"
    }
  ],
  "groups": [
    { "name": "Basic", "collapsed": false }
  ]
}
```

**See Also**: `operators.list`, `operators.categories`, `pipeline.set_params`

---

### 6.3 `pipeline.` — DAG 管线（16 个命令）

DAG 管线域是 imgcore 的核心——一个有向无环图（DAG）的图像处理管线。节点代表处理算子，边代表数据流。

**状态管理策略**:
- **前端为主**: 实时编辑（拖拽节点、临时连线）在 ReactFlow 前端处理
- **后端同步**: 关键操作（保存、加载、执行、验证）同步到后端
- **撤销/重做**: 由前端 zundo 管理（50 步历史），后端不做 undo stack

```mermaid
sequenceDiagram
    participant FE as 前端 (ReactFlow)
    participant BE as 后端

    Note over FE,BE: 实时编辑
    FE->>FE: 拖拽/连线/选中
    Note over FE: 无后端调用

    Note over FE,BE: 关键操作
    FE->>BE: pipeline.add_node
    BE->>FE: return node_id
    FE->>BE: pipeline.connect_nodes
    BE->>FE: return edge_id
    FE->>BE: pipeline.set_params
    BE->>FE: ok

    Note over FE,BE: 持久化
    FE->>BE: pipeline.save / pipeline.load
    BE->>FE: saved/loaded

    Note over FE,BE: 执行
    FE->>BE: pipeline.execute
    BE->>FE: execution_id
    BE->>FE: event preview_updated (recomputing)
    BE->>FE: event preview_updated (ok/error)
```

**后端图表示 (`PersistedGraph`)**:

```rust
// crates/imgcore-dag/src/persistence.rs
pub struct PersistedGraph {
    pub format_version: u32,
    pub nodes: Vec<PersistedNode>,
    pub edges: Vec<PersistedEdge>,
}

pub struct PersistedNode {
    pub id: u64,           // 节点 ID（u64 类型）
    pub op_id: String,     // 算子 ID
    pub params: Value,     // JSON 对象：参数键值对
}

pub struct PersistedEdge {
    pub src: u64,          // 源节点 ID
    pub src_port: u8,      // 源端口索引
    pub dst: u64,          // 目标节点 ID
    pub dst_port: u8,      // 目标端口索引
}
```

**注意**: 后端管线使用 `u64` 类型的节点 ID，而非 `Uuid`。设计文档中使用 `Uuid`，但实际代码使用自增 `u64`。

---

#### `pipeline.save` — 保存管线为预设

将当前的 DAG 图保存为命名预设。

**Declaration**:
```rust
pub async fn pipeline_save(
    name: String,
    description: Option<String>,
    graph: serde_json::Value,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `name` | `String` | 是 | 预设名称 |
| `description` | `Option<String>` | 否 | 预设描述 |
| `graph` | `serde_json::Value` | 是 | 序列化的 `PersistedGraph` |

**Return Value — `Uuid`**: 新创建的预设 ID。

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `invalid_graph` | 反序列化失败（graph JSON 格式不正确） |

**Discussion**:
- `pipeline.save` 和 `presets.save` 的区别：`pipeline.save` 创建新的命名预设，`presets.save` 更新已有的预设。
- 传入的 `graph` 必须是一个有效的 `PersistedGraph` JSON 结构。

**Example**:
```json
// Request:
{
  "name": "My Preset",
  "description": "Exposure + Tone Curve",
  "graph": {
    "format_version": 1,
    "nodes": [
      { "id": 1, "op_id": "builtin:exposure", "params": { "ev": 1.0 } },
      { "id": 2, "op_id": "builtin:tone_curve", "params": { "curve": [], "mode": "rgb" } }
    ],
    "edges": [
      { "src": 1, "src_port": 0, "dst": 2, "dst_port": 0 }
    ]
  }
}
```
```json
// Response:
"550e8400-e29b-41d4-a716-446655440000"
```

**See Also**: `pipeline.load`, `presets.save`

---

#### `pipeline.load` — 加载管线预设

加载已保存的管线预设，返回完整的 `PersistedGraph`。

**Declaration**:
```rust
pub async fn pipeline_load(
    preset_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `preset_id` | `Uuid` | 是 | 预设 ID |

**Return Value — `serde_json::Value`**: 反序列化的 `PersistedGraph`。

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `not_found` | 预设 ID 不存在 |
| `serialize_error` | 序列化失败 |

**Discussion**:
- 加载的预设不会自动设置为活跃管线。前端需要在 `pipeline.load` 后手动将节点/边设置到 ReactFlow 状态。
- 返回值与 `pipeline.save` 的 `graph` 参数格式相同。

**Example**:
```json
// Request:
{ "preset_id": "550e8400-e29b-41d4-a716-446655440000" }
```
```json
// Response:
{
  "format_version": 1,
  "nodes": [
    { "id": 1, "op_id": "builtin:exposure", "params": { "ev": 1.0 } }
  ],
  "edges": []
}
```

**See Also**: `pipeline.save`, `presets.get`

---

#### `pipeline.add_node` — 添加节点

向当前活跃管线添加一个新算子节点。

**Declaration**:
```rust
pub async fn pipeline_add_node(
    req: AddNodeRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<NodeResponse>
```

**Parameters — `AddNodeRequest`**:

| 字段 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `op_id` | `String` | 是 | 算子 ID |
| `params` | `Option<serde_json::Value>` | 否 | 初始参数 JSON（可选） |

**Return Value — `NodeResponse`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | `u64` | 自动生成的节点 ID |
| `op_id` | `String` | 算子 ID |

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `operator_not_found` | `op_id` 不存在（当前未验证） |

**Discussion**:
- 节点 ID 自增：新 ID = 现有节点中最大 ID + 1（从 1 开始）。
- 如果当前没有活跃管线，会自动创建一个空的 `PersistedGraph`。
- 前端应将返回的 `id` 存储在 ReactFlow 节点数据中，用于后续的连线、参数设置等操作。

**Example**:
```json
// Request:
{ "req": { "opId": "builtin:exposure", "params": { "ev": 0.0 } } }
```
```json
// Response:
{ "id": 1, "op_id": "builtin:exposure" }
```

**See Also**: `pipeline.remove_node`, `operators.list`

---

#### `pipeline.remove_node` — 删除节点

从活跃管线中删除一个节点及其关联的所有连线。

**Declaration**:
```rust
pub async fn pipeline_remove_node(
    node_id: u64,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `node_id` | `u64` | 是 | 要删除的节点 ID |

**Return Value**: `()`

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `no_active_pipeline` | 没有活跃管线 |

**Discussion**:
- 删除节点时也会移除所有连接到此节点的边（作为源或目标）。
- 此操作不可撤销——后端不做 undo stack，前端应实现撤销功能。

**Example**:
```json
// Request:
{ "node_id": 1 }
```
```json
// Response:
null
```

**See Also**: `pipeline.add_node`, `pipeline.disconnect_nodes`

---

#### `pipeline.rename_node` — 重命名节点

为节点设置自定义标签，存储在节点参数的 `_label` 字段中。

**Declaration**:
```rust
pub async fn pipeline_rename_node(
    node_id: u64,
    label: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `node_id` | `u64` | 是 | 节点 ID |
| `label` | `String` | 是 | 新的标签名称 |

**Return Value**: `()`

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `no_active_pipeline` | 没有活跃管线 |
| `node_not_found` | 节点 ID 不存在 |

**Discussion**:
- 标签存储在 `PersistedNode.params._label` 中（元数据字段），不是节点的独立字段。
- 如果 `params` 为空（`Value::Null`），会创建一个新的 `Object` 来存储 `_label`。
- 所有以前缀 `_` 开头的参数键被视为元数据，`pipeline.get_params` 会过滤掉这些键。

**Example**:
```json
// Request:
{ "node_id": 1, "label": "My Exposure" }
```
```json
// Response:
null
```

**See Also**: `pipeline.toggle_node`, `pipeline.get_params`

---

#### `pipeline.toggle_node` — 启用/禁用节点

启用或禁用一个节点，状态存储在节点参数的 `_enabled` 字段中。

**Declaration**:
```rust
pub async fn pipeline_toggle_node(
    node_id: u64,
    enabled: bool,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `node_id` | `u64` | 是 | 节点 ID |
| `enabled` | `bool` | 是 | `true` 启用，`false` 禁用 |

**Return Value**: `()`

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `no_active_pipeline` | 没有活跃管线 |
| `node_not_found` | 节点 ID 不存在 |

**Discussion**:
- 禁用节点后，DAG 执行时应跳过该节点（前端和后端都需要处理）。
- `_enabled` 以布尔值存储在 `params._enabled` 中。

**Example**:
```json
// Request:
{ "node_id": 1, "enabled": false }
```
```json
// Response:
null
```

**See Also**: `pipeline.rename_node`, `pipeline.execute`

---

#### `pipeline.connect_nodes` — 连接两个节点

在两个节点之间创建一条数据流边。

**Declaration**:
```rust
pub async fn pipeline_connect_nodes(
    req: ConnectNodesRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<EdgeResponse>
```

**Parameters — `ConnectNodesRequest`**:

| 字段 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `source_node` | `u64` | 是 | 源节点 ID |
| `source_port` | `u8` | 是 | 源输出端口索引 |
| `target_node` | `u64` | 是 | 目标节点 ID |
| `target_port` | `u8` | 是 | 目标输入端口索引 |

**Return Value — `EdgeResponse`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `source_node` | `u64` | 源节点 ID |
| `source_port` | `u8` | 源端口索引 |
| `target_node` | `u64` | 目标节点 ID |
| `target_port` | `u8` | 目标端口索引 |

**Errors**（F32 修正）:

| 错误码 | 条件 |
|--------|------|
| `no_active_pipeline` | 没有活跃管线 |
| `not_found` | 源或目标节点不存在 |
| `duplicate_edge` | 相同的边已存在 |
| `incompatible_ports` | 端口类型不兼容 |
| `would_create_cycle` | 会导致循环依赖 |

**Discussion**（F32 修正）:
- **循环检测已实现**：`connect_nodes` 通过 `would_create_cycle`（拓扑检查）
  阻止产生循环的连边，不再返回成功。
- 端口使用 `u8` 索引而非字符串 ID，与前端 ReactFlow 的端口句柄映射需约定一致。

**Example**:
```json
// Request:
{
  "req": {
    "sourceNode": 1,
    "sourcePort": 0,
    "targetNode": 2,
    "targetPort": 0
  }
}
```
```json
// Response:
{
  "source_node": 1,
  "source_port": 0,
  "target_node": 2,
  "target_port": 0
}
```

**See Also**: `pipeline.disconnect_nodes`, `pipeline.add_node`

---

#### `pipeline.disconnect_nodes` — 断开连接

移除两个节点之间的指定边。

**Declaration**:
```rust
pub async fn pipeline_disconnect_nodes(
    source_node: u64,
    source_port: u8,
    target_node: u64,
    target_port: u8,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `source_node` | `u64` | 是 | 源节点 ID |
| `source_port` | `u8` | 是 | 源端口索引 |
| `target_node` | `u64` | 是 | 目标节点 ID |
| `target_port` | `u8` | 是 | 目标端口索引 |

**Return Value**: `()`

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `no_active_pipeline` | 没有活跃管线 |
| `edge_not_found` | 指定的边不存在 |

**Discussion**:
- 与 `pipeline.connect_nodes` 使用结构化请求参数不同，`disconnect_nodes` 使用展开的四个独立参数。
- 前端需要在调用前找到要删除的边的准确源/目标信息。

**Example**:
```json
// Request:
{
  "sourceNode": 1,
  "sourcePort": 0,
  "targetNode": 2,
  "targetPort": 0
}
```
```json
// Response:
null
```

**See Also**: `pipeline.connect_nodes`, `pipeline.remove_node`

---

#### `pipeline.copy_node` — 复制节点

复制指定节点的算子类型和参数（返回序列化数据，不添加到图中）。

**Declaration**:
```rust
pub async fn pipeline_copy_node(
    node_id: u64,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<CopiedNodeData>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `node_id` | `u64` | 是 | 源节点 ID |

**Return Value — `CopiedNodeData`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `op_id` | `String` | 算子 ID |
| `params` | `serde_json::Value` | 参数 JSON（包含 `_label`, `_enabled` 等元数据） |

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `no_active_pipeline` | 没有活跃管线 |
| `node_not_found` | 节点 ID 不存在 |

**Discussion**:
- `copy_node` 只返回节点数据，不向图中添加任何内容。前端需要将复制的数据保存到剪贴板，稍后通过 `pipeline.add_node` 创建。
- 与 `duplicate_node` 不同，`duplicate_node` 直接在图内创建副本。

**Example**:
```json
// Request:
{ "node_id": 1 }
```
```json
// Response:
{
  "op_id": "builtin:exposure",
  "params": { "ev": 1.5, "_label": "My Exposure" }
}
```

**See Also**: `pipeline.duplicate_node`, `pipeline.add_node`

---

#### `pipeline.duplicate_node` — 复制节点（图内）

在图内创建指定节点的副本，立即添加到图中。

**Declaration**:
```rust
pub async fn pipeline_duplicate_node(
    req: DuplicateNodeRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value>
```

**Parameters — `DuplicateNodeRequest`**:

| 字段 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `source_node_id` | `u64` | 是 | 源节点 ID |
| `position_x` | `f64` | 是 | 新节点 X 位置 |
| `position_y` | `f64` | 是 | 新节点 Y 位置 |

**Return Value — `serde_json::Value`**:

```json
{ "id": 2 }
```

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | `u64` | 新节点的 ID |

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `no_active_pipeline` | 没有活跃管线 |
| `node_not_found` | 源节点不存在 |

**Discussion**:
- `duplicate_node` 直接在图内创建并添加副本节点，与 `copy_node` + `add_node` 的区别在于它是单步骤完成。
- 副本完全复制源节点的 `op_id` 和 `params`（包括 `_label`, `_enabled` 等元数据）。
- 新节点 ID 通过自增生成。
- 位置信息（`position_x`, `position_y`）当前被接收但不存储在后端——前端负责位置管理。

**Example**:
```json
// Request:
{
  "req": {
    "sourceNodeId": 1,
    "positionX": 200,
    "positionY": 300
  }
}
```
```json
// Response:
{ "id": 2 }
```

**See Also**: `pipeline.copy_node`, `pipeline.add_node`

---

#### `pipeline.set_params` — 设置节点参数（v2 修复版）

更新指定节点的参数，当前为全量替换合并（非覆盖已存在键）。

**Declaration**:
```rust
pub async fn pipeline_set_params(
    req: SetParamsRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters — `SetParamsRequest`**:

| 字段 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `node_id` | `u64` | 是 | 节点 ID |
| `params` | `HashMap<String, serde_json::Value>` | 是 | 参数键值对 |

**Return Value**: `()`

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `no_active_pipeline` / `graph_empty` | 没有活跃管线 |
| `node_not_found` | 节点 ID 不存在 |

**Discussion**:
- **v2 修复**: 旧版 `set_dag_param` 是 no-op（空实现），v2 的 `set_params` 写入后端缓存。
- 当前实现执行参数合并（插入/更新已有键），不是全量替换。这意味着：
  - 传入 `{ "ev": 1.5 }` 时，节点上已有的其他参数不受影响。
  - 要清除参数，前端需要显式传入 `null` 或 `Value::Null`。
- 参数写入后经 `validate_node_params`（以算子 schema 为准）校验，
  非法参数返回 `invalid_params`（audit F19 命令层兜底，UI 保存路径即拒绝）。
- 脏节点标记/主动重算由执行层事件流驱动（`preview_updated`），此处不重复实现。
- `_label` 和 `_enabled` 元数据参数不会被 `get_params` 返回（被 `_` 前缀过滤），但 `set_params` 可以覆盖它们。

**Example**:
```json
// Request:
{
  "req": {
    "nodeId": 1,
    "params": { "ev": 2.0 }
  }
}
```
```json
// Response:
null
```

**See Also**: `pipeline.get_params`, `operators.schema`

---

#### `pipeline.get_params` — 获取节点参数

获取指定节点的参数值（不包含 `_` 前缀的元数据字段）。

**Declaration**:
```rust
pub async fn pipeline_get_params(
    node_id: u64,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<HashMap<String, serde_json::Value>>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `node_id` | `u64` | 是 | 节点 ID |

**Return Value — `HashMap<String, serde_json::Value>`**: 参数键值对映射。

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `no_active_pipeline` / `graph_empty` | 没有活跃管线 |
| `node_not_found` | 节点 ID 不存在 |

**Discussion**:
- 自动过滤 `_label`, `_enabled` 等元数据字段（以 `_` 开头的键被排除）。
- 如果节点参数为空或无参数对象，返回空 `HashMap`。
- 与 `operators.schema` 配合使用：Schema 定义参数结构，`get_params` 获取当前值。

**Example**:
```json
// Request:
{ "nodeId": 1 }
```
```json
// Response:
{
  "ev": 2.0,
  "mode": "rgb"
}
```

**See Also**: `pipeline.set_params`, `operators.schema`

---

#### `pipeline.execute` — 异步执行 DAG

触发当前活跃管线的异步执行。

**Declaration**:
```rust
pub async fn pipeline_execute(
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value>
```

**Parameters**: 无（但需要 `AppHandle` 用于事件发射）

**Return Value — `serde_json::Value`**:

```json
{ "execution_id": "uuid" }
```

| 字段 | 类型 | 说明 |
|------|------|------|
| `execution_id` | `string` (Uuid) | 执行会话 ID |

**Errors**:

| 错误码 | 条件 |
|--------|------|
| `graph_empty` | 没有活跃管线或管线为空 |

**Discussion**（F32 修正）:
- **真实实现**：不再 sleep 模拟。执行流程：
  1. 校验活跃管线与活动文件（`graph_empty` / `no_active_file` 错误）
  2. 并发守卫：写锁内原子检查执行状态，运行中 → `pipeline_busy` 拒绝并发
  3. 取消令牌注册（与 preview 共用注册表）
  4. 发射 `preview_updated`（status: `"recomputing"`，附带日志增量）
  5. `tokio::spawn` 后台执行 `render_pipeline_for_file`（spawn_blocking +
     rayon 内层并行），完成回调驱动终态事件（取消 → 静默、过期 → 不覆写）
- 返回 `{ "execution_id": "uuid" }`。

**数据流**:
```mermaid
sequenceDiagram
    participant FE as 前端
    participant BE as 后端
    participant DAG as imgcore-dag

    FE->>BE: pipeline.execute()
    BE->>DAG: topo sort + 并行执行
    BE->>FE: emit preview_updated (recomputing)
    DAG-->>BE: 节点 1 done
    DAG-->>BE: 节点 2 done
    BE->>FE: emit preview_updated (ok, image_url)
    FE->>FE: PreviewCanvas 刷新图像
```

**Example**:
```json
// Request: {}
```
```json
// Response:
{ "execution_id": "550e8400-e29b-41d4-a716-446655440000" }
```

**See Also**: `pipeline.validate`, `preview.request`, `PreviewUpdated` event

---

#### `pipeline.validate` — 验证 DAG 完整性

验证当前管线的拓扑有效性和引用完整性。

**Declaration**:
```rust
pub async fn pipeline_validate(
    node_id: Option<u64>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<ValidationResult>
```

**Parameters**:

| 参数 | 类型 | 必需 | 默认值 | 说明 |
|------|------|:----:|:------:|------|
| `node_id` | `Option<u64>` | 否 | `None` | 指定节点验证；`None` 验证全图 |

**Return Value — `ValidationResult`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `valid` | `bool` | 是否无错误（不包含 `"error"` 级别的 issue） |
| `issues` | `Vec<ValidationIssue>` | 验证问题列表 |

**ValidationIssue**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `severity` | `String` | 严重级别：`"error"` / `"warning"` / `"info"` |
| `node_id` | `Option<u64>` | 关联节点 ID（可选） |
| `message` | `String` | 问题描述 |
| `code` | `String` | 问题代码：`"empty_graph"` / `"invalid_edge_source"` / `"invalid_edge_target"` / `"node_not_found"` |

**Errors**: 无（空管线返回 `{ valid: true, issues: [] }`）

**当前验证规则**（F32 修正）:
1. 如果管线为空，产生一条 `warning` 级别问题（code: `empty_graph`）
2. 检查所有边的源节点是否存在
3. 检查所有边的目标节点是否存在
4. 如指定了 `node_id`，验证该节点是否存在

**补充验证规则**（设计规格）:
1. 所有必须端口已连接
2. 无循环依赖（拓扑排序检查——`connect_nodes` 阶段已前置拦截）
3. 所有 `op_id` 有效（在 `operators.list` 中）
4. 输入节点存在 / 输出节点存在

**Example**:
```json
// Request:
{ "nodeId": null }
```
```json
// Response:
{
  "valid": true,
  "issues": [
    {
      "severity": "warning",
      "node_id": null,
      "message": "Pipeline graph is empty",
      "code": "empty_graph"
    }
  ]
}
```

**See Also**: `pipeline.execute`, `pipeline.connect_nodes`

---

#### `pipeline.status` — 获取管线执行状态

返回当前管线的状态概览。

**Declaration**:
```rust
pub async fn pipeline_status(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<PipelineStatus>
```

**Parameters**: 无

**Return Value — `PipelineStatus`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `state` | `String` | 管线状态：`"idle"` / `"computing"` / `"done"` / `"error"` |
| `node_count` | `usize` | 节点数量 |
| `edge_count` | `usize` | 边数量 |
| `execution_time_ms` | `Option<u64>` | 上次执行耗时（ms） |
| `error_summary` | `Option<String>` | 错误摘要 |

**Errors**: 无（无活跃管线返回空状态）

**Discussion**:
- **v2 修复**: 旧版 `get_dag_state` 返回 error（stub），v2 的 `status` 实现了完整返回。
- 当前 `state` 始终为 `"idle"`——执行状态更新将在 `pipeline.execute` 正式实现后添加。
- 设计规格中的 `node_states: HashMap<Uuid, NodeState>` 尚未实现。

**Example**:
```json
// Request: {}
```
```json
// Response:
{
  "state": "idle",
  "node_count": 2,
  "edge_count": 1,
  "execution_time_ms": null,
  "error_summary": null
}
```

**See Also**: `pipeline.execute`, `pipeline.logs`

---

#### `pipeline.logs` — 获取管线执行日志

返回管线执行过程中的错误日志。

**Declaration**:
```rust
pub async fn pipeline_logs(
    max_count: Option<u32>,
) -> ApiResult<Vec<serde_json::Value>>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `max_count` | `Option<u32>` | 否 | 最大返回条数 |

**Return Value — `Vec<serde_json::Value>`**: 日志条目列表。

**Errors**: 无

**Discussion**（F32 修正）:
- **真实实现**：按当前执行 `execution_id` 从统一日志环（`log_buffer`）过滤返回，
  默认最多 50 条；**无活跃执行时返回空列表**（该行为是真实语义，非骨架）。
- 日志条目与 `app_event` 的 `log_entry`/`batch_progress.logs` 同源
  （`types/log.ts` 的 `LogEntry` 结构）。

**Example**:
```json
// Request:
{ "maxCount": 50 }
```
```json
// Response:
[]
```

**See Also**: `pipeline.status`, `LogError` event

---

### 6.4 `groups.` — 文件分组（7 个命令）

文件分组域管理照片库中的文件集合。分组用于 GroupChips 组件的快速文件筛选。

```mermaid
erDiagram
    FileGroup ||--o{ FileEntry : contains
    FileGroup {
        uuid id PK
        string name
        string color
        datetime created_at
    }
    FileEntry {
        uuid id PK
        string path
        u64 size
        i64 mtime
        i8 rating
        string[] tags
    }
```

---

#### `groups.list` — 列出所有分组

**Declaration**:
```rust
pub async fn groups_list(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<FileGroup>>
```

**Parameters**: 无

**Return Value — `Vec<FileGroup>`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | `Uuid` | 分组 ID |
| `name` | `String` | 分组名称 |
| `file_ids` | `HashSet<Uuid>` | 包含的文件 ID 集合 |
| `color` | `Option<String>` | 分组色标（十六进制） |
| `created_at` | `i64` | 创建时间（Unix 时间戳） |

**Errors**: 无

**Example**:
```json
// Response:
[
  {
    "id": "550e8400-...",
    "name": "Landscapes",
    "file_ids": ["660e8400-...", "770e8400-..."],
    "color": "#10b981",
    "created_at": 1721385600
  }
]
```

**See Also**: `groups.create`, `groups.remove`

---

#### `groups.create` — 创建新分组

**Declaration**:
```rust
pub async fn groups_create(
    name: String,
    file_ids: Vec<Uuid>,
    color: Option<String>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid>
```

**Parameters**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `name` | `String` | 是 | 分组名称 |
| `file_ids` | `Vec<Uuid>` | 是 | 初始包含的文件 ID 列表（可为空） |
| `color` | `Option<String>` | 否 | 分组色标 |

**Return Value — `Uuid`**: 新创建的分组 ID。

**Errors**: `create_failed`

---

#### `groups.remove` — 删除分组

**Declaration**:
```rust
pub async fn groups_remove(
    group_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**: `group_id: Uuid`

**Errors**: 无（不存在的 ID 静默忽略）

---

#### `groups.rename` — 重命名分组

**Declaration**:
```rust
pub async fn groups_rename(
    group_id: Uuid,
    name: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**: `group_id: Uuid`, `name: String`

**Errors**: `group_not_found`

---

#### `groups.add_files` — 添加文件到分组（v2 修复版）

**Declaration**:
```rust
pub async fn groups_add_files(
    group_id: Uuid,
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**: `group_id: Uuid`, `file_ids: Vec<Uuid>`

**Errors**: `group_not_found`

**Discussion**:
- **v2 修复**: 旧版 `add_to_group` 是 stub（返回 `"not implemented"`），v2 实现了完整功能。
- 文件被添加到分组的 `file_ids` 集合中，重复 ID 自动去重（使用 `HashSet`）。

---

#### `groups.remove_files` — 从分组移除文件

**Declaration**:
```rust
pub async fn groups_remove_files(
    group_id: Uuid,
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**: `group_id: Uuid`, `file_ids: Vec<Uuid>`

**Errors**: `group_not_found`

**Discussion**:
- 移除不存在的文件 ID 会静默忽略（`HashSet::remove` 对不在集合中的键无操作）。

---

#### `groups.set_color` — 设置分组色标

**Declaration**:
```rust
pub async fn groups_set_color(
    group_id: Uuid,
    color: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**: `group_id: Uuid`, `color: String`（十六进制色值，如 `"#10b981"`）

**Errors**: `group_not_found`

**Discussion**:
- 色标用于 GroupChips 的装饰色点（5x5像素）。

---

### 6.5 `presets.` — 管线预设（3 个命令）

管线预设管理，用于保存和加载处理管线配置。

---

#### `presets.list` — 列出所有预设摘要

**Declaration**:
```rust
pub async fn presets_list(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<PresetSummary>>
```

**Parameters**: 无

**Return Value — `Vec<PresetSummary>`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | `Uuid` | 预设 ID |
| `name` | `String` | 预设名称 |
| `description` | `Option<String>` | 描述（空字符串时返回 `None`） |
| `created_at` | `i64` | 创建时间 |
| `modified_at` | `i64` | 最后修改时间 |
| `node_count` | `u32` | 管线节点数 |

**Errors**: 无

---

#### `presets.get` — 获取预设详情

**Declaration**:
```rust
pub async fn presets_get(
    preset_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Preset>
```

**Parameters**: `preset_id: Uuid`

**Return Value — `Preset`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | `Uuid` | 预设 ID |
| `name` | `String` | 预设名称 |
| `graph` | `PersistedGraph` | 完整的管线图数据 |
| `metadata` | `PresetMetadata` | 元数据（含 `created_at`, `updated_at`, `description`, `icon_path`） |

**Errors**: `preset_not_found`

---

#### `presets.save` — 保存/更新预设

**Declaration**:
```rust
pub async fn presets_save(
    preset: Preset,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**: `preset: Preset`（完整 Preset 对象）

**Errors**: 无

**Discussion**:
- **Upsert 语义**: 如果 `preset.id` 已存在，替换整个预设；否则插入新预设。
- 与 `pipeline.save` 的区别：`presets.save` 接收完整的 `Preset` 对象（含预设元数据），而 `pipeline.save` 从散参数创建新预设。

---

### 6.6 `batch.` — 批处理（7 个命令）

批处理域管理批量图像处理任务的创建、调度、控制和状态查询。

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Running: batch.start
    Running --> Paused: batch.pause
    Paused --> Running: batch.resume
    Running --> Completed: 全部完成
    Running --> Cancelled: batch.cancel
    Paused --> Cancelled: batch.cancel
    Running --> Error: 致命错误
    Error --> Running: batch.retry
    Completed --> [*]
    Cancelled --> [*]
```

---

#### `batch.start` — 启动批处理

**Declaration**:
```rust
pub async fn batch_start(
    req: BatchStartRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid>
```

**Parameters — `BatchStartRequest`**:

| 字段 | 类型 | 必需 | 默认值 | 说明 |
|------|------|:----:|:------:|------|
| `preset_id` | `Uuid` | 是 | — | 使用的预设 ID |
| `file_ids` | `Vec<Uuid>` | 是 | — | 要处理的文件 ID 列表 |
| `concurrency` | `Option<u32>` | 否 | `None` | 并发数（调度器默认值） |
| `retry_count` | `Option<u32>` | 否 | `None` | 失败重试次数 |
| `retry_delay_sec` | `Option<u32>` | 否 | `None` | 重试间隔（秒） |
| `on_error` | `Option<String>` | 否 | `None` | 错误模式：`"pause"` / `"skip"` / `"continue"` |
| `output_dir` | `Option<String>` | 否 | `"."` | 输出目录 |

**Return Value — `Uuid`**: 批处理会话 ID。

**Errors**: `preset_not_found`, `file_not_found`, `batch_error`

**Discussion**:
- 使用 `imgcore-tasks` 的 `BatchScheduler` 执行。
- 创建输出路径为 `{output_dir}/{filename}`。
- 预设通过 `Arc` 共享给调度器。

---

#### `batch.cancel` — 取消批处理

**Declaration**:
```rust
pub async fn batch_cancel(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**: 无（不同于设计规格，当前实现忽略 `batch_id`）

**Errors**: 无

---

#### `batch.pause` — 暂停批处理

**Declaration**:
```rust
pub async fn batch_pause(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**: 无

**Discussion**: 暂停时当前文件完成后即停，已处理结果保留。

---

#### `batch.resume` — 恢复批处理

**Declaration**:
```rust
pub async fn batch_resume(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters**: 无

---

#### `batch.status` — 获取批处理状态（v2 修复版）

**Declaration**:
```rust
pub async fn batch_status(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<BatchFullStatus>
```

**Parameters**: 无（不同于设计规格 `batch_id: Option<Uuid>`）

**Return Value — `BatchFullStatus`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `batch_id` | `Uuid` | 批处理 ID |
| `state` | `String` | 状态：`"idle"` / `"running"` / `"paused"` / `"completed"` / `"cancelled"` / `"error"` |
| `items` | `Vec<BatchItemStatus>` | 单项状态列表（**当前为空**） |
| `total` | `u32` | 总文件数 |
| `done` | `u32` | 已完成数 |
| `success` | `u32` | 成功数 |
| `failed` | `u32` | 失败数 |
| `started_at` | `Option<i64>` | 开始时间 |
| `elapsed_sec` | `Option<u64>` | 已用时间 |
| `eta_sec` | `Option<u64>` | 预估剩余时间 |

**BatchItemStatus**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `file_id` | `Uuid` | 文件 ID |
| `file_name` | `String` | 文件名 |
| `status` | `String` | 单项状态：`"pending"` / `"processing"` / `"success"` / `"error"` |
| `progress` | `f32` | 单项进度（0.0 ~ 1.0） |
| `error` | `Option<String>` | 错误消息 |
| `duration_ms` | `Option<u64>` | 处理耗时 |

**Errors**: 无

**Discussion**:
- **v2 修复**: 旧版 `get_batch_state` 返回 error，v2 实现了基于 `BatchProgress` 通道的实时状态读取。
- 使用 `tokio::sync::watch::Receiver` 订阅最新进度。
- `items` 列表当前始终为空（批量项状态未追踪）。

---

#### `batch.retry` — 重试失败项

**Declaration**:
```rust
pub async fn batch_retry(
    req: BatchRetryRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>
```

**Parameters — `BatchRetryRequest`**:

| 字段 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `batch_id` | `Uuid` | 是 | 批处理 ID |
| `file_ids` | `Vec<Uuid>` | 是 | 要重试的文件 ID 列表 |

**Errors**: `batch_not_found`、`not_failed`（文件不处于失败状态）

**Discussion**（F32 修正）:
- **真实实现**：从批处理历史查找 `batch_id`（无 → `batch_not_found`）；
  指定 `file_ids`（空 → 全部 failed 项；无 failed 项 → `batch_retry_empty`）
  并重新入队调度，返回新的批次 ID。

---

#### `batch.params` — 获取批处理默认参数

**Declaration**:
```rust
pub async fn batch_params() -> ApiResult<BatchProcessParams>
```

**Parameters**: 无（此命令在 `main.rs` 的 `generate_handler!` 中注册，但设计规格中未列入）

**Return Value — `BatchProcessParams`**:

| 字段 | 类型 | 默认值 | 说明 |
|------|------|:------:|------|
| `concurrency` | `u32` | `4` | 默认并发数 |
| `retry_count` | `u32` | `3` | 默认重试次数 |
| `retry_delay_sec` | `u32` | `5` | 默认重试间隔（秒） |
| `on_error` | `String` | `"pause"` | 默认错误处理模式 |

---

### 6.7 `preview.` — 图像预览（3 个命令）

预览域管理渲染任务的创建、状态查询和取消。

```mermaid
sequenceDiagram
    participant FE as 前端
    participant BE as 后端

    Note over FE,BE: 用户调整参数
    FE->>BE: preview.request(fileId, pipelineId)
    BE->>FE: render_id (Uuid)
    BE->>FE: emit app_event (preview_updated, recomputing)
    Note over BE: 后台计算中...
    BE->>FE: emit app_event (preview_updated, ok, imageUrl)
    Note over FE,BE: 或轮询查询
    FE->>BE: preview.status(renderId)
    BE->>FE: { state: "done", imageId, ... }

    Note over FE,BE: 切换文件/参数时取消旧渲染
    FE->>BE: preview.cancel(oldRenderId)
    BE->>FE: ok
```

---

#### `preview.request` — 请求预览渲染

**Declaration**:
```rust
pub async fn preview_request(
    req: PreviewRequest,
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid>
```

**Parameters — `PreviewRequest`**:

| 字段 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `file_id` | `Uuid` | 是 | 要渲染的文件 ID |
| `pipeline_id` | `Option<Uuid>` | 否 | 管线 ID（`None` 表示使用活跃管线） |

**Return Value — `Uuid`**: 渲染任务 ID。

**Errors**: `file_not_found`, `pipeline_not_found`

**Discussion**（F32 修正）:
- **真实实现**：不再 sleep 模拟。流程：
  - 校验文件存在，注册取消令牌（`register_render_cancel`）
  - 在 `RENDER_STATES` 中插入初始状态（`"rendering"`, progress: 0.0）
  - 发射 `preview_updated` 事件（status: `"recomputing"`，附带日志增量）
  - `tokio::spawn` 后台执行 `render_pipeline_for_file`（spawn_blocking +
    rayon 内层并行），完成回调更新状态为 `"done"` 并发射完成事件；
    取消 → 静默、过期 → 不覆写状态、不 emit（P0-E-3/4）

---

#### `preview.status` — 查询渲染状态

**Declaration**:
```rust
pub async fn preview_status(
    render_id: Uuid,
) -> ApiResult<PreviewStatus>
```

**Parameters**: `render_id: Uuid`

**Return Value — `PreviewStatus`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `state` | `String` | 状态：`"idle"` / `"rendering"` / `"done"` / `"error"` |
| `progress` | `Option<f32>` | 进度（0.0 ~ 1.0） |
| `image_id` | `Option<Uuid>` | 渲染完成的图像 ID |
| `error` | `Option<String>` | 错误消息 |

**Errors**: `render_not_found`

---

#### `preview.cancel` — 取消渲染

**Declaration**:
```rust
pub async fn preview_cancel(
    render_id: Uuid,
) -> ApiResult<()>
```

**Parameters**: `render_id: Uuid`

**Errors**: `render_not_found`

**Discussion**:
- 将渲染状态设置为 `"idle"`，但不中断正在执行的后台任务。
- 正式实现应配合 `CancelToken` 中断实际渲染。

---

### 6.8 `settings.` — 应用设置（2 个命令）

---

#### `settings.get` — 获取所有设置

**Declaration**（F32 修正）:
```rust
pub async fn settings_get(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Settings>
```

**Parameters**: 无

**Return Value — `Settings`**（F32 修正：真实返回持久化的 `AppState.settings`，
非 stub。以下为完整结构）:

**Base settings**:
| 字段 | 类型 | 默认值 | 说明 |
|------|------|:------:|------|
| `gps_provider` | `GpsProvider` | `"none"` | GPS 服务商 |
| `gps_api_keys` | `HashMap<GpsProvider, String>` | `{}` | GPS API 密钥 |
| `smart_debounce_ms` | `u64` | `100` | 消抖时间（ms） |
| `thumbnail_cache_mb` | `u64` | `100` | 缩略图缓存（MB） |
| `raw_engine` | `RawEngine` | `"libraw"` | Raw 解码引擎 |
| `default_output_format` | `String` | `"jxl"` | 默认输出格式 |
| `default_output_dir` | `Option<PathBuf>` | `None` | 默认输出路径 |
| `default_jxl_effort` | `i64` | `7` | JXL 编码努力度 |
| `default_jxl_distance` | `f64` | `1.0` | JXL 质量距离 |
| `default_avif_quality` | `i64` | `90` | AVIF 质量 |
| `default_heif_quality` | `i64` | `90` | HEIF 质量 |

**Extended settings (v2)**:
| 字段 | 类型 | 默认值 | 说明 |
|------|------|:------:|------|
| `theme` | `Option<String>` | `None` | 主题：`"dark"` / `"light"` / `"system"` |
| `language` | `Option<String>` | `None` | 语言：`"en"` / `"zh"` / `"ja"` |
| `preview_cache_mb` | `Option<u64>` | `None` (默认 2048) | 预览缓存大小（MB） |
| `auto_clear_cache` | `Option<bool>` | `None` (默认 false) | 自动清理缓存 |
| `worker_threads` | `Option<u32>` | `None` (默认 4) | 工作线程数 |
| `gpu_acceleration` | `Option<bool>` | `None` (默认 false) | GPU 加速 |
| `default_jpeg_quality` | `Option<i64>` | `None` (默认 95) | JPEG 质量 (0-100) |
| `plugin_directory` | `Option<String>` | `None` | 插件目录路径 |
| `log_level` | `Option<String>` | `None` | 日志级别 |
| `max_log_size_mb` | `Option<u64>` | `None` (默认 50) | 日志最大大小 |

**Errors**: 无

**Discussion**（F32 修正）:
- **真实实现**：读取 `AppState.settings`（`RwLock<AppSettings>`）并完整返回——
  与 `frontend/src/types/settings.ts` 的 `AppSettings` 一一对应（snake_case）。
- 前端 `settingsApi.get()` 经 `toFrontend` 映射使用，不再有 stub 值。

**前端类型对照** (`frontend/src/types/settings.ts`):
```typescript
export interface AppSettings {
  gpsProvider: 'none' | 'gaode' | 'baidu' | 'google';
  gpsApiKeys: Record<string, string>;
  smartDebounceMs: number;
  thumbnailCacheMb: number;
  rawEngine: 'libraw' | 'libraw_rs';
  defaultOutputFormat: 'jxl' | 'avif' | 'heif' | 'png' | 'jpeg' | 'tiff';
  defaultOutputDir: string;
  defaultJxlEffort: number;
  defaultJxlDistance: number;
  defaultAvifQuality: number;
  defaultHeifQuality: number;
  autoSaveIntervalMs: number;
  thumbnailSize: 'tiny' | 'small' | 'medium' | 'large';
  showGrid: boolean;
  snapToGrid: boolean;
  gridSize: number;
  themeMode: 'light' | 'dark' | 'system';
  language: 'en' | 'zh-CN' | 'ja';
}
```

---

#### `settings.set` — 更新设置

**Declaration**（F32 修正）:
```rust
pub async fn settings_set(
    value: SettingsPatch,
    wrapper: State<'_, AppStateWrapper>,
    app: tauri::AppHandle,
) -> ApiResult<()>
```

**Parameters**: `value: SettingsPatch`（**合并载荷**——只覆盖出现的字段，未出现/
`null` 字段保留现值；F15 修复前会清零未管理字段）

**Errors**: `save_error`（持久化失败）

**Discussion**（F32 修正）:
- **真实实现**：合并写入 `AppState.settings` 并持久化（`save()`），随后发射
  `SettingsChanged` 事件（`app_event` 单通道）——前端
  `onSettingsChanged → loadSettings` 刷新设置面板。

---

### 6.9 `system.` — 系统状态（4 个命令）

---

#### `system.ping` — 健康检测

**Declaration**:
```rust
pub async fn system_ping() -> ApiResult<serde_json::Value>
```

**Parameters**: 无

**Return Value — `serde_json::Value`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `status` | `String` | 状态：`"ok"` |
| `version` | `String` | 应用版本（来自 `CARGO_PKG_VERSION`） |
| `uptime_sec` | `u64` | 后端启动后经过秒数 |

**Errors**: 无

**Discussion**:
- 建议前端每 5 秒轮询一次。
- 超时应判定为后端连接断开。
- 使用 `LazyLock<Instant>` 测量启动时间。

---

#### `system.info` — 系统资源信息

**Declaration**:
```rust
pub async fn system_info(wrapper: State<'_, AppStateWrapper>) -> ApiResult<serde_json::Value>
```

**Parameters**: 无

**Return Value — `serde_json::Value`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `memory.total_mb` | `u64` | 总内存（MB，当前返回 0） |
| `memory.used_mb` | `u64` | 已用内存（MB，当前返回 0） |
| `memory.process_mb` | `u64` | 本进程内存（MB，当前返回 0） |
| `cache.thumbnail_cache_mb` | `u64` | 缩略图缓存大小（来自设置） |
| `cache.thumbnail_cache_count` | `u32` | 缩略图缓存数量（当前返回 0） |
| `cache.preview_cache_mb` | `u64` | 预览缓存大小（来自设置） |

**Errors**: 无

**Discussion**:
- **内存信息为骨架实现**: `total_mb`, `used_mb`, `process_mb` 均返回 0。
- 缓存信息部分来自 `AppState.settings`。

---

#### `system.diagnostics` — 诊断信息

**Declaration**:
```rust
pub async fn system_diagnostics(wrapper: State<'_, AppStateWrapper>) -> ApiResult<serde_json::Value>
```

**Parameters**: 无

**Return Value — `serde_json::Value`**:

| 字段 | 类型 | 说明 |
|------|------|------|
| `dag_nodes` | `u32` | 当前管线节点数（当前返回 0） |
| `dag_edges` | `u32` | 当前管线边数（当前返回 0） |
| `loaded_plugins` | `Vec<String>` | 已加载插件列表（当前返回 `[]`） |
| `cache_hit_ratio` | `f64` | 缓存命中率（当前返回 0.0） |
| `active_tasks` | `u32` | 活动任务数（当前返回 0） |
| `recent_logs` | `Vec<LogEntry>` | 最近日志（当前返回 `[]`） |

**Errors**: 无

---

#### `system.geocode` — 地理编码（v2 修复版合并）

**Declaration**:
```rust
pub async fn system_geocode(
    _req: GeocodeRequest,
) -> ApiResult<serde_json::Value>
```

**Parameters — `GeocodeRequest`**:

| 字段 | 类型 | 必需 | 说明 |
|------|------|:----:|------|
| `mode` | `String` | 是 | 模式：`"reverse"`（坐标→地址）或 `"forward"`（地址→坐标） |
| `lat` | `Option<f64>` | 反向时需要 | 纬度 |
| `lon` | `Option<f64>` | 反向时需要 | 经度 |
| `address` | `Option<String>` | 正向时需要 | 地址 |

**Errors**: `not_implemented`（未配置 GPS API key 时的真实行为）

**Discussion**（F32 修正）:
- **真实行为**：当前实现要求 `imgcore-gps` 的服务商 API key 配置，未配置即返回
  `not_implemented`（非临时骨架）。配置后按 `GeocodeRequest.mode` 走
  高德/百度/Google 反向/正向地理编码。
- v2 将旧版两个独立命令（`geocode_query` 和 `geocode_search`）合并为一个。

---

---

## 7. 类型定义

### 7.1 核心类型

**`ApiError`** (`crates/imgcore-tui/src/error.rs`):
```rust
pub struct ApiError {
    pub code: String,
    pub message: String,
    pub details: Option<serde_json::Value>,
}

pub type ApiResult<T> = Result<T, ApiError>;
```

**`FileEntry`** (`crates/imgcore-state/src/library.rs`):
```rust
pub struct FileEntry {
    pub id: Uuid,
    pub path: PathBuf,
    pub size: u64,
    pub mtime: i64,
    pub rating: Option<i8>,
    pub tags: Vec<String>,
}
```

**`FileGroup`** (`crates/imgcore-state/src/library.rs`):
```rust
pub struct FileGroup {
    pub id: Uuid,
    pub name: String,
    pub file_ids: HashSet<Uuid>,
    pub color: Option<String>,
    pub created_at: i64,
}
```

**`AppState`** (`crates/imgcore-state/src/app_state.rs`):
```rust
pub struct AppState {
    pub version: u32,
    pub presets: Vec<Preset>,
    pub library: FileLibrary,
    pub settings: Settings,
    pub last_batch: Option<BatchSnapshot>,
    pub active_pipeline: Option<PersistedGraph>,
}
```

### 7.2 后端类型

**`PersistedGraph`** (`crates/imgcore-dag/src/persistence.rs`):
```rust
pub struct PersistedGraph {
    pub format_version: u32,
    pub nodes: Vec<PersistedNode>,
    pub edges: Vec<PersistedEdge>,
}

pub struct PersistedNode {
    pub id: u64,
    pub op_id: String,
    pub params: serde_json::Value,
}

pub struct PersistedEdge {
    pub src: u64,
    pub src_port: u8,
    pub dst: u64,
    pub dst_port: u8,
}
```

**`Preset`** (`crates/imgcore-state/src/preset.rs`):
```rust
pub struct Preset {
    pub id: Uuid,
    pub name: String,
    pub graph: PersistedGraph,
    pub metadata: PresetMetadata,
}

pub struct PresetMetadata {
    pub created_at: i64,
    pub updated_at: i64,
    pub description: String,
    pub icon_path: Option<PathBuf>,
}
```

**`Settings`** (`crates/imgcore-state/src/settings.rs`):
```rust
pub struct Settings {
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

    // v2 新增（均为 Option，默认为 None）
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
}

pub enum GpsProvider { None, Gaode, Baidu, Google }
pub enum RawEngine { LibrawRs, LibRaw }
```

**`AppEvent`** (`crates/imgcore-tui/src/events.rs`):
```rust
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AppEvent {
    BatchProgress { batch_id: Uuid, state: String, done: u32, total: u32,
                    success: u32, failed: u32, current_file: Option<String>,
                    stages: Vec<StageInfo>, elapsed_sec: u64, eta_sec: Option<u64> },
    PreviewUpdated { node_id: Uuid, image_id: Uuid, status: String,
                     image_url: Option<String> },
    ThumbnailReady { file_id: Uuid, size: String, image_id: Uuid },
    LogError { file_id: Option<Uuid>, error: String, severity: String,
               timestamp: i64 },
    StateChanged { state_kind: String },
    SettingsChanged,
}
```

### 7.3 前端 TypeScript 类型对照

**`frontend/src/types/image.ts`**:
```typescript
export type ImageId = string;
export type ThumbnailSize = 'tiny' | 'small' | 'medium' | 'large';

export interface FileEntry {
  id: ImageId;
  path: string;
  name: string;
  size: number;
  mtime: number;
  width?: number;
  height?: number;
  format?: string;
  orientation?: number;
  thumbnailUrl?: string;
}
```

**`frontend/src/types/operator.ts`**:
```typescript
export type OperatorId = string;

export interface OperatorDescriptor {
  id: OperatorId;
  name: string;
  description: string;
  category: OpCategoryKind;
  icon?: string;
  params: ParamSchema[];
  inputPorts: string[];
  outputPorts: string[];
  version: string;
}

export interface OperatorInstance {
  id: string;
  opId: OperatorId;
  x: number; y: number;
  params: Record<string, unknown>;
  enabled: boolean;
  label?: string;
}
```

**`frontend/src/types/pipeline.ts`**:
```typescript
export type PipelineId = string;

export interface PipelineNode {
  id: string;
  type: string;
  position: { x: number; y: number };
  data: OperatorInstance;
}

export interface PipelineEdge {
  id: string;
  source: string;
  target: string;
  sourceHandle?: string;
  targetHandle?: string;
  type?: 'default' | 'smoothstep' | 'straight';
  animated?: boolean;
}
```

**`frontend/src/types/events.ts`**:
```typescript
export type AppEventKind =
  | 'batch_progress' | 'preview_updated' | 'thumbnail_ready'
  | 'log_error' | 'state_changed' | 'settings_changed';

export interface BatchProgressEvent extends AppEventBase {
  kind: 'batch_progress';
  progress: BatchProgress;
}
export interface PreviewUpdatedEvent extends AppEventBase {
  kind: 'preview_updated';
  nodeId: string; imageId: string; status: string;
}
export interface ThumbnailReadyEvent extends AppEventBase {
  kind: 'thumbnail_ready';
  fileId: ImageId; size: ThumbnailSize; imageId: string;
}
export interface LogErrorEvent extends AppEventBase {
  kind: 'log_error';
  fileId?: ImageId; error: string;
}
export interface StateChangedEvent extends AppEventBase {
  kind: 'state_changed'; kindName: string;
}
export interface SettingsChangedEvent extends AppEventBase {
  kind: 'settings_changed';
}
```

**`frontend/src/types/settings.ts`**:
```typescript
export interface AppSettings {
  gpsProvider: 'none' | 'gaode' | 'baidu' | 'google';
  gpsApiKeys: Record<string, string>;
  smartDebounceMs: number;
  thumbnailCacheMb: number;
  rawEngine: 'libraw' | 'libraw_rs';
  defaultOutputFormat: 'jxl' | 'avif' | 'heif' | 'png' | 'jpeg' | 'tiff';
  defaultOutputDir: string;
  defaultJxlEffort: number;
  defaultJxlDistance: number;
  defaultAvifQuality: number;
  defaultHeifQuality: number;
  autoSaveIntervalMs: number;
  thumbnailSize: 'tiny' | 'small' | 'medium' | 'large';
  showGrid: boolean;
  snapToGrid: boolean;
  gridSize: number;
  themeMode: 'light' | 'dark' | 'system';
  language: 'en' | 'zh-CN' | 'ja';
}
```

---

## 8. 最佳实践

### 8.1 推荐的数据流模式

#### 文件管理流

```mermaid
sequenceDiagram
    participant UI as 用户操作
    participant FE as 前端 Store
    participant BE as 后端

    UI->>FE: 打开 Import 对话框
    FE->>BE: files.open_dialog (或 @tauri-apps/plugin-dialog)
    BE->>FE: [path1, path2, ...]
    FE->>BE: files.add(paths)
    BE->>FE: [FileEntry, ...]
    FE->>BE: files.thumbnails(fileIds, "small")
    BE->>FE: [SharedImage, ...]
    Note over FE: 更新 Filmstrip 列表
    Note over FE: 在后台预热大尺寸缩略图
    FE->>BE: files.thumbnails(fileIds, "medium")
```

#### 管线编辑流

```mermaid
sequenceDiagram
    participant FE as 前端 ReactFlow
    participant BE as 后端

    Note over FE: 用户拖入算子
    FE->>BE: operators.schema(opId)
    BE->>FE: OperatorSchema (含 Widget 类型)
    FE->>BE: pipeline.add_node(opId)
    BE->>FE: { id, op_id }

    Note over FE: 用户连接节点
    FE->>BE: pipeline.connect_nodes(src, srcPort, dst, dstPort)

    Note over FE: 用户调整参数
    FE->>BE: pipeline.get_params(nodeId)
    BE->>FE: { ev: 0, ... }
    Note over FE: 渲染 ParameterPanel
    FE->>FE: 根据 Widget 类型渲染控件
    Note over FE: 用户拖动滑块
    FE->>BE: pipeline.set_params(nodeId, { ev: 1.5 })
    FE->>BE: preview.request(fileId)
    Note over BE: 接收 preview_updated 事件
```

#### 批处理流

```mermaid
sequenceDiagram
    participant FE as 前端
    participant BE as 后端

    FE->>BE: presets.list()
    BE->>FE: [PresetSummary]
    FE->>BE: batch.start({ presetId, fileIds, ... })
    BE->>FE: batchId (Uuid)

    Note over FE,BE: 异步处理
    BE->>FE: event batch_progress { done: 1, total: 10, ... }
    BE->>FE: event batch_progress { done: 2, total: 10, ... }

    FE->>BE: batch.pause()
    BE->>FE: event batch_progress { state: "paused" }

    FE->>BE: batch.resume()
    BE->>FE: event batch_progress { state: "running" }

    Note over FE,BE: 处理完成
    BE->>FE: event batch_progress { state: "completed", done: 10 }
```

### 8.2 错误处理模式

**通用错误处理推荐**:

```typescript
// 前端 API 调用包装器
async function apiCall<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (err) {
    const apiErr = err as { code: string; message: string; details?: unknown };

    // 骨架方法静默降级
    if (apiErr.code === 'not_implemented') {
      console.warn(`[API] ${command} is not yet implemented`);
      return null as unknown as T;
    }

    // 资源未找到—通知 UI 更新
    if (apiErr.code.endsWith('_not_found')) {
      console.warn(`[API] ${command}: ${apiErr.message}`);
      // 触发 store 清理
    }

    // 验证错误—显示在 UI 中
    if (apiErr.code.startsWith('invalid_') || apiErr.code.startsWith('graph_')) {
      showValidationError(apiErr.message);
    }

    // 重新抛出，让调用者决定如何处理
    throw apiErr;
  }
}
```

**连接断开检测**:
```typescript
// 每 5 秒检查连接状态
let connected = false;

setInterval(async () => {
  try {
    const result = await invoke('system.ping', {}, { timeout: 3000 });
    if (!connected) {
      connected = true;
      onReconnected();
    }
  } catch {
    if (connected) {
      connected = false;
      onDisconnected();
    }
  }
}, 5000);
```

### 8.3 性能优化

**1. 缩略图预加载策略**:
- 使用 `files.thumbnails` 批量请求而非逐文件请求。
- Filmstrip 可见区域使用 `"small"` 尺寸，缓存命中后升级到 `"medium"`。
- 监听 `thumbnail_ready` 事件更新缓存。

**2. 预览防抖**:
- 前端对参数变化进行消抖（默认 100ms），避免频繁调用 `preview.request`。
- 切换文件或参数时先 `preview.cancel` 旧请求。

**3. 批量处理并发控制**:
- 默认并发数 4，根据 CPU 核心数和图像大小调整。
- 使用 `batch.pause` 在后台负载高时暂停。

**4. DAG 编辑性能**:
- 实时编辑（拖拽、连线）纯前端处理，无需后端调用。
- 仅在关键操作（添加/删除节点、设置参数、保存/加载）时调用后端。
- 验证操作（`pipeline.validate`）可按需触发，无需每次编辑都调用。

### 8.4 管线状态管理策略

```
后端状态 (AppState.active_pipeline)       前端状态 (ReactFlow)
┌──────────────────────┐                ┌──────────────────────┐
│  PersistedGraph      │                │  nodes: PipelineNode[]│
│  - nodes: Vec<Node>  │  ── load ──▶  │  edges: PipelineEdge[]│
│  - edges: Vec<Edge>  │  ◀── save ──  │  viewport: Viewport   │
│                      │                │  selection: Selection │
│  📌 节点和边的权威   │                │  📌 视图和选择状态   │
│  📌 参数的权威存储   │                │  📌 撤销栈 (50步)    │
│  📌 执行时的数据源   │                │                      │
└──────────────────────┘                └──────────────────────┘
```

**同步策略**:
1. **前端主导编辑**: 拖拽位置、边动画、选中状态——纯前端，不同步。
2. **关键操作同步**: `add_node`, `remove_node`, `connect_nodes` 等操作同时更新后端。
3. **立即同步**: `set_params` 立即写入后端，前端不维护参数副本。
4. **批量同步**: `pipeline.set_graph` 用于全量保存（如自动保存或 Ctrl+S）。
5. **持久化**: `pipeline.save` 将整个管线保存为命名的 `Preset`。

**推荐的前端 Store 结构**:
```typescript
interface PipelineStore {
  // 前端独有状态
  nodes: PipelineNode[];
  edges: PipelineEdge[];
  viewport: Viewport;
  selectedNodeId: string | null;
  undoStack: Snapshot[];

  // 操作
  addNode: (opId: string) => Promise<void>;
  removeNode: (nodeId: string) => Promise<void>;
  connectNodes: (source: string, target: string) => Promise<void>;
  setParam: (nodeId: string, key: string, value: unknown) => Promise<void>;
  save: (name: string) => Promise<string>;
  load: (presetId: string) => Promise<void>;
}
```

---

> **文档结束** | imgcore Backend API v2 Reference
> 如有疑问或建议，请联系 imgcore 开发团队。

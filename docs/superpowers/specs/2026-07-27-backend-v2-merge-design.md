# 后端 V2 API 合并与集成设计

> **版本**: 1.0
> **状态**: 已批准
> **最后更新**: 2026-07-27
> **目标**: 将 `backend-api-v2-design` 工作树的 V2 API 合并到主分支，替换 V1 flat 命令，完成前后端集成

---

## 1. 设计决策

### 决策记录

| # | 决策 | 选择 | 备选 | 理由 |
|---|------|------|------|------|
| 1 | V1/V2 共存策略 | **直接替换 V1** | V1+V2 共存 | 前端全部调用 V2，V1 无保留价值 |
| 2 | 参数风格 | **Flat 参数为主** | Struct 参数 | Tauri 2 原生支持 snake_case→camelCase，无需 serde rename |
| 3 | Struct 例外 | `BatchStartRequest` + `ConnectNodesRequest` 保留 | 全扁平 | 参数≥4 且有语义聚合价值，加 `rename_all` |
| 4 | 命令命名 | `{domain}_{action}` 函数 + 注册为 `{domain}.{action}` | — | 与前端 API 层一致 |

### 架构变化

```
Before (当前):
  lib.rs → pub mod commands → commands.rs (单文件，22 个 V1 命令)

After (合并后):
  lib.rs → pub mod commands → commands/ (目录)     ← 重写
  lib.rs → pub mod error                          ← 新增
  events.rs                                       ← 重写（统一 AppEvent）
  Cargo.toml                                      ← 加依赖
  main.rs                                         ← 注册 55 个 V2 命令
```

---

## 2. 差异分析

### 命令覆盖

前端 `frontend/src/api/` 调用 55 个 V2 命令，V2 worktree 已实现 52 个，缺失 3 个：

| 缺失命令 | 原因 | 修复方式 |
|:---------|:-----|:---------|
| `pipeline.get_graph` | V2 worktree 未实现 | 新增，返回 `state.active_pipeline` |
| `pipeline.set_graph` | V2 worktree 未实现 | 新增，写入 `state.active_pipeline` |
| `settings.set` | V2 worktree 未实现 | 新增，写入 `state.settings` |

### 参数不兼容

所有使用 struct 参数的 V2 命令需要改为扁平参数（见 §3 规则），涉及：
- `files_set_rating` → 扁平: `file_id, rating, color_label`
- `files_set_tags` → 扁平: `file_id, tags`
- `files_open_dialog` → 扁平: `multiple, filters`
- `pipeline_add_node` → 扁平: `op_id, position`（新增 position 支持）
- `pipeline_set_params` → 扁平: `node_id, params`
- `pipeline_duplicate_node` → 扁平: `source_node_id, position_x, position_y`
- `batch_retry` → 扁平: `batch_id, file_ids`
- `preview_request` → 扁平: `file_id, pipeline_id`

保留 struct（加 `#[serde(rename_all = "camelCase")]`）：
- `batch_start(req: BatchStartRequest)` — 6+ 参数有聚合价值
- `pipeline_connect_nodes(req: ConnectNodesRequest)` — 4 参数语义为 edge

### 签名不匹配

| 命令 | 前端传参 | V2 实现 | 修复 |
|:-----|:---------|:--------|:-----|
| `pipeline.disconnect_nodes` | `{ edgeId }` | 4 个字段 | **后端**改为 `edge_id: u64`，按 ID 找边 |
| `batch.cancel` | `{ batchId }` | 无参数 | 加 `batch_id: Option<Uuid>` |
| `batch.pause` | `{ batchId }` | 无参数 | 加 `batch_id: Option<Uuid>` |
| `batch.resume` | `{ batchId }` | 无参数 | 加 `batch_id: Option<Uuid>` |
| `batch.status` | `{ batchId }` | 无参数 | 加 `batch_id: Option<Uuid>` |

---

## 3. 实现规则

### 3.1 Flat 参数规则

```rust
// ✅ 推荐：扁平参数
#[tauri::command]
pub async fn files_set_rating(
    file_id: Uuid,              // JS → fileId (自动转换)
    rating: Option<i8>,         // JS → rating
    color_label: Option<String>,// JS → colorLabel
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()>

// ✅ 保留 struct 的条件：≥4 参数且有语义聚合价值
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]  // ← 必须加
pub struct BatchStartRequest {
    pub preset_id: Uuid,
    pub file_ids: Vec<Uuid>,
    pub concurrency: Option<u32>,
    pub retry_count: Option<u32>,
    pub retry_delay_sec: Option<u32>,
    pub on_error: Option<String>,
    pub output_dir: Option<String>,
}

#[tauri::command]
pub async fn batch_start(
    req: BatchStartRequest,     // ← struct 方式
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid>
```

### 3.2 返回值规则

- 所有命令返回 `ApiResult<T>`（`crate::error::ApiResult`）
- 错误使用 `api_err!` 宏：`Err(api_err!("file_not_found", "msg"))`
- 复杂返回类型对应前端 TypeScript 类型定义

### 3.3 事件发射

- 统一通道 `app_event`，`#[serde(tag = "kind")]` 枚举
- 6 种事件：`BatchProgress`、`PreviewUpdated`、`ThumbnailReady`、`LogError`、`StateChanged`、`SettingsChanged`
- 使用 `app.emit("app_event", serde_json::json!({...}))`

---

## 4. 文件变更清单

| 文件 | 操作 | 说明 |
|:-----|:-----|:------|
| `Cargo.toml` (workspace) | 无变更 | — |
| `crates/imgcore-tui/Cargo.toml` | **修改** | 加 `imgcore-dag` 依赖、`tauri-build` build-dep |
| `crates/imgcore-tui/build.rs` | **从 V2 复制** | tauri-build 构建脚本 |
| `crates/imgcore-tui/src/lib.rs` | **修改** | 加 `pub mod error` |
| `crates/imgcore-tui/src/error.rs` | **从 V2 复制** | `ApiError` + `ApiResult<T>` + `api_err!` |
| `crates/imgcore-tui/src/commands.rs` | **删除** | 被 `commands/` 目录替换 |
| `crates/imgcore-tui/src/commands/mod.rs` | **从 V2 复制 + 改** | 保留 V1 命令 + 9 个 V2 模块（去除 struct 参数） |
| `crates/imgcore-tui/src/commands/files.rs` | **从 V2 复制 + 改** | 扁平参数化 |
| `crates/imgcore-tui/src/commands/groups.rs` | **从 V2 复制** | ✅ 已全扁平 |
| `crates/imgcore-tui/src/commands/operators/` | **从 V2 复制** | 无参数问题 |
| `crates/imgcore-tui/src/commands/pipeline.rs` | **从 V2 复制 + 改** | 扁平化 + 加 `get_graph`/`set_graph` + 改 `disconnect_nodes` |
| `crates/imgcore-tui/src/commands/presets.rs` | **从 V2 复制** | ✅ 已全扁平 |
| `crates/imgcore-tui/src/commands/batch.rs` | **从 V2 复制 + 改** | 扁平化 + 加 `batch_id` 参数 |
| `crates/imgcore-tui/src/commands/preview.rs` | **从 V2 复制 + 改** | 扁平化 |
| `crates/imgcore-tui/src/commands/settings.rs` | **重写** | 实现 `settings_get` + `settings_set` |
| `crates/imgcore-tui/src/commands/system.rs` | **从 V2 复制** | ✅ |
| `crates/imgcore-tui/src/events.rs` | **重写** | 统一 `AppEvent` 枚举 |
| `crates/imgcore-tui/src/main.rs` | **重写** | 只注册 V2 命令 |

---

## 5. 源文件引用

本设计直接基于以下源文件：

- V2 worktree: `.claude/worktrees/backend-api-v2-design/crates/imgcore-tui/src/`
- 前端 API: `frontend/src/api/*.ts`
- V2 设计文档: `docs/superpowers/specs/2026-07-26-backend-api-v2-design.md`

---

## 6. 风险与缓解

| 风险 | 缓解 |
|:-----|:------|
| 参数不匹配导致前端调用失败 | 实现后按前端 API 层逐条验证参数名和类型 |
| 编译错误（缺少依赖） | 提前确认 `imgcore-dag` crate 的可访问性 |
| State 结构差异 (`active_pipeline` 等) | state.rs 中 `AppState` 已包含 `active_pipeline: Option<PersistedGraph>` |

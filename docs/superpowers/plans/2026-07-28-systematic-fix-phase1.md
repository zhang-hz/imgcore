# 系统性修复 Phase 1 实现计划 — 后端核心 + 事件系统 + API 层

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fix backend data model, persistence, event system, and API type mismatches identified in the comprehensive review.

**Architecture:** Three work streams: (1) Rust backend — PersistedNode refactoring, persistence auto-save, event field alignment; (2) Frontend TypeScript — event type cleanup, API call alignment; (3) Cross-cutting — parameter structures and return types.

**Tech Stack:** Rust (tauri 2, serde, uuid, tokio), TypeScript (React 19, Zustand 5, @tauri-apps/api v2)

---

## 修改文件总览

| # | 文件 | 操作 | 职责 |
|---|------|------|------|
| 1 | `crates/imgcore-dag/src/persistence.rs` | 修改 | PersistedNode/PersistedEdge 数据结构 |
| 2 | `crates/imgcore-tui/src/commands/pipeline.rs` | 修改 | 18 个 pipeline 命令适配新类型 |
| 3 | `crates/imgcore-tui/src/state.rs` | 修改 | 添加 is_dirty 标志 + auto_save 逻辑 |
| 4 | `crates/imgcore-tui/src/events.rs` | 修改 | ThumbnailReady.image_id → image_url |
| 5 | `crates/imgcore-tui/src/commands/files.rs` | 修改 | 写命令追加 save() |
| 6 | `crates/imgcore-tui/src/commands/groups.rs` | 修改 | 写命令追加 save() + Uuid 类型清理 |
| 7 | `crates/imgcore-tui/src/commands/settings.rs` | 修改 | 写命令追加 save() |
| 8 | `crates/imgcore-tui/src/commands/batch.rs` | 修改 | BatchFullStatus 补 stages 字段 |
| 9 | `frontend/src/types/events.ts` | 修改 | 删除 AppEvent camelCase 类型 |
| 10 | `frontend/src/api/events.ts` | 修改 | `api.listen<AppEventPayload>` |
| 11 | `frontend/src/App.tsx` | 修改 | 删除 as unknown as 转型 |
| 12 | `frontend/src/api/pipeline.ts` | 修改 | addNode/duplicateNode 返回类型 |
| 13 | `frontend/src/api/files.ts` | 修改 | thumbnails 返回类型改为 JSON |
| 14 | `frontend/src/api/batch.ts` | 修改 | start 参数包裹 + 补充 params() |
| 15 | `frontend/src/api/system.ts` | 修改 | 补充 geocode() |
| 16 | `frontend/src/stores/useFilmstripStore.ts` | 修改 | thumbnails 处理逻辑 |
| 17 | `frontend/src/stores/usePipelineStore.ts` | 修改 | onPreviewUpdated 类型 |
| 18 | `frontend/src/stores/useAppStore.ts` | 修改 | onStateChanged 类型 |
| 19 | `frontend/src/stores/useBatchStore.ts` | 修改 | onBatchProgress 类型 |
| 20 | `frontend/src/stores/useSettingsStore.ts` | 修改 | onSettingsChanged 类型 |

---

### Task 1: PersistedNode 数据结构重构

**Files:**
- Modify: `crates/imgcore-dag/src/persistence.rs`

**Interfaces:**
- Consumes: `uuid::Uuid`, `serde::{Serialize, Deserialize}`
- Produces: `PersistedNode { id: Uuid, ... }`, `PersistedEdge { src: Uuid, src_port: String, ... }`, `Position { x: f64, y: f64 }`

- [ ] **Step 1: 重写 PersistedNode 结构体**

```rust
// crates/imgcore-dag/src/persistence.rs

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

pub const PERSISTENCE_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedGraph {
    pub format_version: u32,
    pub nodes: Vec<PersistedNode>,
    pub edges: Vec<PersistedEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedNode {
    pub id: Uuid,
    pub op_id: String,
    pub params: Value,
    // 从 params._* 提升为一级字段
    pub label: Option<String>,
    pub enabled: bool,
    pub position: Option<Position>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedEdge {
    #[serde(default = "uuid_new")]
    pub id: Uuid,
    pub src: Uuid,
    pub src_port: String,
    pub dst: Uuid,
    pub dst_port: String,
}

fn uuid_new() -> Uuid {
    Uuid::new_v4()
}

impl Default for PersistedGraph {
    fn default() -> Self {
        Self {
            format_version: PERSISTENCE_FORMAT_VERSION,
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }
}
```

- [ ] **Step 2: 运行 cargo build 验证编译**

```bash
cargo build -p imgcore-dag
```

Expected: 0 errors. Note: `crates/imgcore-tui` may fail due to type mismatches — this is expected until Task 2.

- [ ] **Step 3: Commit**

```bash
git add crates/imgcore-dag/src/persistence.rs
git commit -m "fix(persistence): refactor PersistedNode/Edge with proper fields"
```

---

### Task 2: Pipeline 命令适配新类型

**Files:**
- Modify: `crates/imgcore-tui/src/commands/pipeline.rs`

**Interfaces:**
- Consumes: `PersistedNode`, `PersistedEdge`, `Position` from `imgcore_dag::persistence`
- Produces: All pipeline commands return/accept new types

- [ ] **Step 1: 更新 imports 和辅助类型**

```rust
// crates/imgcore-tui/src/commands/pipeline.rs
use crate::api_err;
use crate::error::ApiResult;
use crate::events::AppEvent;
use crate::AppStateWrapper;
use imgcore_dag::persistence::{PersistedGraph, PersistedNode, Position};
use serde::{Deserialize, Serialize};
use tauri::{Emitter, State};
use uuid::Uuid;

// 删除旧的 PipelineGraphResponse, NodeResponse, Position 等类型
```

- [ ] **Step 2: 重写 pipeline_get_graph**

```rust
#[tauri::command]
pub async fn pipeline_get_graph(
    _pipeline_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<PersistedGraph> {
    let state = wrapper.0.state.read();
    match &state.active_pipeline {
        Some(graph) => Ok(graph.clone()),
        None => Ok(PersistedGraph::default()),
    }
}
```

- [ ] **Step 3: 重写 pipeline_set_graph + pipeline_save**

```rust
#[tauri::command]
pub async fn pipeline_set_graph(
    graph: PersistedGraph,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let mut state = wrapper.0.state.write();
    state.active_pipeline = Some(graph);
    Ok(Uuid::new_v4())
}

#[tauri::command]
pub async fn pipeline_save(
    name: String,
    description: Option<String>,
    graph: PersistedGraph,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let now = chrono::Utc::now().timestamp();
    let preset = imgcore_state::Preset {
        id: Uuid::new_v4(),
        name,
        graph: imgcore_dag::persistence::PersistedGraph {
            nodes: graph.nodes,
            edges: graph.edges,
            format_version: imgcore_dag::persistence::PERSISTENCE_FORMAT_VERSION,
        },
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
```

- [ ] **Step 4: 重写 pipeline_add_node**

```rust
#[tauri::command]
pub async fn pipeline_add_node(
    op_id: String,
    position: Option<Position>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<PersistedNode> {
    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .get_or_insert_with(PersistedGraph::default);
    
    let node = PersistedNode {
        id: Uuid::new_v4(),
        op_id,
        params: serde_json::json!({}),
        label: None,
        enabled: true,
        position,
    };
    pipeline.nodes.push(node.clone());
    Ok(node)
}
```

- [ ] **Step 5: 重写 pipeline_remove_node**

```rust
#[tauri::command]
pub async fn pipeline_remove_node(
    node_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    let pipeline = state.active_pipeline.as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    
    let before = pipeline.nodes.len();
    pipeline.nodes.retain(|n| n.id != node_id);
    if pipeline.nodes.len() == before {
        return Err(api_err!("node_not_found", format!("node {} not found", node_id)));
    }
    pipeline.edges.retain(|e| e.src != node_id && e.dst != node_id);
    Ok(())
}
```

- [ ] **Step 6: 重写 pipeline_rename_node**

```rust
#[tauri::command]
pub async fn pipeline_rename_node(
    node_id: Uuid,
    label: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    let pipeline = state.active_pipeline.as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    let node = pipeline.nodes.iter_mut()
        .find(|n| n.id == node_id)
        .ok_or_else(|| api_err!("node_not_found", ""))?;
    node.label = Some(label);
    Ok(())
}
```

- [ ] **Step 7: 重写 pipeline_toggle_node**

```rust
#[tauri::command]
pub async fn pipeline_toggle_node(
    node_id: Uuid,
    enabled: bool,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    let pipeline = state.active_pipeline.as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    let node = pipeline.nodes.iter_mut()
        .find(|n| n.id == node_id)
        .ok_or_else(|| api_err!("node_not_found", ""))?;
    node.enabled = enabled;
    Ok(())
}
```

- [ ] **Step 8: 重写 pipeline_connect_nodes**

```rust
#[tauri::command]
pub async fn pipeline_connect_nodes(
    source_node: Uuid,
    source_port: String,
    target_node: Uuid,
    target_port: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<String> {
    let mut state = wrapper.0.state.write();
    let pipeline = state.active_pipeline.as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;

    if !pipeline.nodes.iter().any(|n| n.id == source_node) {
        return Err(api_err!("not_found", format!("source node {} not found", source_node)));
    }
    if !pipeline.nodes.iter().any(|n| n.id == target_node) {
        return Err(api_err!("not_found", format!("target node {} not found", target_node)));
    }
    if pipeline.edges.iter().any(|e| e.src == source_node && e.dst == target_node && e.src_port == source_port && e.dst_port == target_port) {
        return Err(api_err!("duplicate_edge", "edge already exists"));
    }

    let edge_id = Uuid::new_v4();
    pipeline.edges.push(imgcore_dag::persistence::PersistedEdge {
        id: edge_id,
        src: source_node,
        src_port: source_port,
        dst: target_node,
        dst_port: target_port,
    });

    Ok(edge_id.to_string())
}
```

- [ ] **Step 9: 重写 pipeline_disconnect_nodes**

```rust
#[tauri::command]
pub async fn pipeline_disconnect_nodes(
    edge_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    let pipeline = state.active_pipeline.as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    let pos = pipeline.edges.iter().position(|e| e.id == edge_id)
        .ok_or_else(|| api_err!("edge_not_found", ""))?;
    pipeline.edges.remove(pos);
    Ok(())
}
```

- [ ] **Step 10: 重写 pipeline_set_params / get_params**

```rust
#[tauri::command]
pub async fn pipeline_set_params(
    node_id: Uuid,
    params: std::collections::HashMap<String, serde_json::Value>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    let pipeline = state.active_pipeline.as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    let node = pipeline.nodes.iter_mut()
        .find(|n| n.id == node_id)
        .ok_or_else(|| api_err!("node_not_found", ""))?;
    if let Some(obj) = node.params.as_object_mut() {
        for (k, v) in params {
            obj.insert(k, v);
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn pipeline_get_params(
    node_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<std::collections::HashMap<String, serde_json::Value>> {
    let state = wrapper.0.state.read();
    let pipeline = state.active_pipeline.as_ref()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    let node = pipeline.nodes.iter()
        .find(|n| n.id == node_id)
        .ok_or_else(|| api_err!("node_not_found", ""))?;
    let mut result = std::collections::HashMap::new();
    if let Some(obj) = node.params.as_object() {
        for (k, v) in obj {
            result.insert(k.clone(), v.clone());
        }
    }
    Ok(result)
}
```

- [ ] **Step 11: 重写 pipeline_copy_node**

```rust
#[derive(Serialize)]
pub struct CopiedNodeData {
    pub op_id: String,
    pub params: serde_json::Value,
    pub label: Option<String>,
    pub enabled: bool,
    pub position: Option<Position>,
}

#[tauri::command]
pub async fn pipeline_copy_node(
    node_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<CopiedNodeData> {
    let state = wrapper.0.state.read();
    let pipeline = state.active_pipeline.as_ref()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    let node = pipeline.nodes.iter()
        .find(|n| n.id == node_id)
        .ok_or_else(|| api_err!("node_not_found", ""))?;
    Ok(CopiedNodeData {
        op_id: node.op_id.clone(),
        params: node.params.clone(),
        label: node.label.clone(),
        enabled: node.enabled,
        position: node.position,
    })
}
```

- [ ] **Step 12: 重写 pipeline_duplicate_node**

```rust
#[tauri::command]
pub async fn pipeline_duplicate_node(
    node_id: Uuid,
    position: Option<Position>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<PersistedNode> {
    let mut state = wrapper.0.state.write();
    let pipeline = state.active_pipeline.as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    let source = pipeline.nodes.iter()
        .find(|n| n.id == node_id)
        .ok_or_else(|| api_err!("node_not_found", ""))?;
    
    let new_node = PersistedNode {
        id: Uuid::new_v4(),
        op_id: source.op_id.clone(),
        params: source.params.clone(),
        label: source.label.clone(),
        enabled: source.enabled,
        position,
    };
    pipeline.nodes.push(new_node.clone());
    Ok(new_node)
}
```

- [ ] **Step 13: 重写 pipeline_execute / validate / status / logs**

```rust
// pipeline_execute — 保持 stub（后续 Sprint 再实现完整管线执行）
// 仅更新类型签名，逻辑不变
#[tauri::command]
pub async fn pipeline_execute(
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    let _ = app.emit("app_event", AppEvent::PreviewUpdated {
        node_id: Uuid::nil(),
        image_id: Uuid::nil(),
        status: "recomputing".into(),
        image_url: None,
    });
    // 保持 mock 执行
    let app_clone = app.clone();
    tokio::spawn(async move {
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        let _ = app_clone.emit("app_event", AppEvent::PreviewUpdated {
            node_id: Uuid::nil(),
            image_id: Uuid::nil(),
            status: "ok".into(),
            image_url: None,
        });
    });
    Ok(serde_json::json!({"execution_id": Uuid::new_v4()}))
}

// pipeline_validate — node_id 类型改为 Option<Uuid>
#[tauri::command]
pub async fn pipeline_validate(
    node_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<ValidationResult> { ... }

// pipeline_status — 不变，但 node_count 数据源于新结构
// pipeline_logs — 不变
```

- [ ] **Step 14: 编译验证 cargo build**

```bash
cargo build -p imgcore-tui --features tauri-backend 2>&1 | grep -E "^error"
```

Expected: 0 errors.

- [ ] **Step 15: Commit**

```bash
git add crates/imgcore-tui/src/commands/pipeline.rs
git commit -m "fix(pipeline): adapt all commands to new PersistedNode types"
```

---

### Task 3: 写命令持久化修复

**Files:**
- Modify: `crates/imgcore-tui/src/commands/files.rs`
- Modify: `crates/imgcore-tui/src/commands/groups.rs`
- Modify: `crates/imgcore-tui/src/commands/settings.rs`
- Modify: `crates/imgcore-tui/src/commands/pipeline.rs`（pipeline_save 命令补 save()）
- Modify: `crates/imgcore-tui/src/state.rs`

**Interfaces:**
- Consumes: `AppStateHandle.save()` — 已有 API
- Produces: 15 个写命令末尾调 `save()`, auto-save 每 30s

- [ ] **Step 1: 确认 AppStateHandle.save() 方法就绪**

Read `crates/imgcore-tui/src/state.rs` to verify `save()` method exists:

```bash
grep -n "async fn save\|fn save" crates/imgcore-tui/src/state.rs
```

Expected: Function exists. If not, this step must add it.

- [ ] **Step 2: 在 state.rs 添加 dirty 标志 + auto_save**

```rust
// crates/imgcore-tui/src/state.rs
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::time::{interval, Duration};

impl AppStateHandle {
    pub fn start_auto_save(&self) {
        let this = self.clone();
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(30));
            loop {
                ticker.tick().await;
                if this.dirty.load(Ordering::Acquire) {
                    let _ = this.save().await;
                    this.dirty.store(false, Ordering::Release);
                }
            }
        });
    }
}

// 在 AppState struct 中增加
// pub dirty: AtomicBool,
// 初始化时设为 AtomicBool::new(false)
```

- [ ] **Step 3: 在 main.rs 中启动 auto_save**

```rust
// crates/imgcore-tui/src/main.rs
let wrapper = imgcore_tui::AppStateWrapper(handle.clone());
handle.start_auto_save();  // ← 在 tauri::Builder 之前启动
```

- [ ] **Step 4: 为 files_add 添加 save()**

```rust
// crates/imgcore-tui/src/commands/files.rs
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
            color_label: None,
            tags: Vec::new(),
        };
        state.library.add_file(entry.clone());
        entries.push(entry);
    }
    drop(state);  // 释放写锁
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(entries)
}
```

- [ ] **Step 5: 为 files_remove 添加 save()**

```rust
#[tauri::command]
pub async fn files_remove(
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    for id in file_ids {
        state.library.remove_file(id);
    }
    drop(state);
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(())
}
```

- [ ] **Step 6: 为 files_set_rating / files_set_tags 添加 save()**

```rust
// files_set_rating — drop(state) 后调 wrapper.0.save().await
// files_set_tags — 同上模式
```

- [ ] **Step 7: 为 groups 所有 6 个写命令添加 save()**

groups_create / groups_remove / groups_rename / groups_add_files / groups_remove_files / groups_set_color — 每个末尾加：

```rust
    drop(state);
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(())
```

- [ ] **Step 8: 为 pipeline_save 添加 save()**

```rust
// pipeline_save 末尾（写入 presets 后）
    drop(state);
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(id)
```

- [ ] **Step 9: 为 settings_set 添加 save()**

```rust
#[tauri::command]
pub async fn settings_set(
    value: Settings,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    wrapper.0.state.write().settings = value;
    drop(state);
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(())
}
```

- [ ] **Step 10: 编译验证**

```bash
cargo build -p imgcore-tui --features tauri-backend 2>&1 | grep "^error"
```

Expected: 0 errors.

- [ ] **Step 11: Commit**

```bash
git add crates/imgcore-tui/src/commands/files.rs crates/imgcore-tui/src/commands/groups.rs crates/imgcore-tui/src/commands/settings.rs crates/imgcore-tui/src/commands/pipeline.rs crates/imgcore-tui/src/state.rs crates/imgcore-tui/src/main.rs
git commit -m "fix(persistence): add save() to 15 write commands + auto-save"
```

---

### Task 4: 事件系统修复 — 后端

**Files:**
- Modify: `crates/imgcore-tui/src/events.rs`
- Modify: `crates/imgcore-tui/src/commands/preview.rs`（ThumbnailReady 发射者）

- [ ] **Step 1: 修改 ThumbnailReady 事件字段**

```rust
// crates/imgcore-tui/src/events.rs
// 旧: ThumbnailReady { file_id: Uuid, size: String, image_id: Uuid },
// 新:
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AppEvent {
    // ... 其他变体不变 ...
    ThumbnailReady {
        file_id: Uuid,
        size: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        image_url: Option<String>,
    },
    // ...
}
```

- [ ] **Step 2: 更新所有 ThumbnailReady 发射点**

```bash
grep -rn "ThumbnailReady" crates/imgcore-tui/src/
```

找到所有 `AppEvent::ThumbnailReady { ... }` 构造，将 `image_id: file_id` 改为 `image_url: None`。

- [ ] **Step 3: 编译验证**

```bash
cargo build -p imgcore-tui --features tauri-backend 2>&1 | grep "^error"
```

Expected: 0 errors.

- [ ] **Step 4: Commit**

```bash
git add crates/imgcore-tui/src/events.rs
git commit -m "fix(events): rename ThumbnailReady.image_id to image_url"
```

---

### Task 5: 事件系统修复 — 前端

**Files:**
- Modify: `frontend/src/types/events.ts`
- Modify: `frontend/src/api/events.ts`
- Modify: `frontend/src/App.tsx`

- [ ] **Step 1: 重写 types/events.ts — 删除 AppEvent camelCase 类型**

```typescript
// frontend/src/types/events.ts
// 删除以下 6 个 interface 和 AppEvent 类型：
// - BatchProgressEvent
// - PreviewUpdatedEvent
// - ThumbnailReadyEvent
// - LogErrorEvent
// - StateChangedEvent
// - SettingsChangedEvent
// - type AppEvent = ... (联合类型)

// 保留以下 Payload 类型（snake_case 字段，匹配后端）：
export interface BatchProgressPayload { ... }
export interface PreviewUpdatedPayload { ... }
export interface ThumbnailReadyPayload { ... }
export interface LogErrorPayload { ... }
export interface StateChangedPayload { ... }
export type SettingsChangedPayload = { kind: 'settings_changed' };

export type AppEventPayload =
  | BatchProgressPayload
  | PreviewUpdatedPayload
  | ThumbnailReadyPayload
  | LogErrorPayload
  | StateChangedPayload
  | SettingsChangedPayload;
```

- [ ] **Step 2: 修正 api/events.ts**

```typescript
// frontend/src/api/events.ts
import { api } from './client';
import type { AppEventPayload } from '../types/events';

interface StoreActions {
  onBatchProgress: (p: AppEventPayload & { kind: 'batch_progress' }) => void;
  onPreviewUpdated: (p: AppEventPayload & { kind: 'preview_updated' }) => void;
  onThumbnailReady: (p: AppEventPayload & { kind: 'thumbnail_ready' }) => void;
  onStateChanged: (p: AppEventPayload & { kind: 'state_changed' }) => void;
  onSettingsChanged: () => void;
}

let stores: Partial<StoreActions> = {};
let unlisten: (() => void) | null = null;

export function registerEventStores(refs: StoreActions) {
  stores = refs;
}

export async function setupEventListeners() {
  if (unlisten) return;
  unlisten = await api.listen<AppEventPayload>('app_event', (payload) => {
    switch (payload.kind) {
      case 'batch_progress':
        stores.onBatchProgress?.(payload);
        break;
      case 'preview_updated':
        stores.onPreviewUpdated?.(payload);
        break;
      case 'thumbnail_ready':
        stores.onThumbnailReady?.(payload);
        break;
      case 'log_error':
        console.error('[Event] log_error:', payload);
        break;
      case 'state_changed':
        stores.onStateChanged?.(payload);
        break;
      case 'settings_changed':
        stores.onSettingsChanged?.();
        break;
    }
  });
}

export function teardownEventListeners() {
  unlisten?.();
  unlisten = null;
}
```

- [ ] **Step 3: 修正 App.tsx — 删除 as unknown as 转型**

```typescript
// frontend/src/App.tsx
// 删除 import { ..., BatchProgressPayload, PreviewUpdatedPayload, ThumbnailReadyPayload } from './types/events';
// 直接使用 AppEventPayload

useEffect(() => {
  registerEventStores({
    onBatchProgress: (p) => {
      useBatchStore.getState().onBatchProgress(p);
    },
    onPreviewUpdated: (p) => {
      usePipelineStore.getState().onPreviewUpdated(p);
    },
    onThumbnailReady: (p) => {
      useFilmstripStore.getState().onThumbnailReady(p);
    },
    onStateChanged: () => useAppStore.getState().onStateChanged(),
    onSettingsChanged: () => useSettingsStore.getState().onSettingsChanged(),
  });
  setupEventListeners();

  return () => {
    teardownEventListeners();
  };
}, []);
```

- [ ] **Step 4: TypeScript 编译验证**

```bash
cd frontend && npx tsc --noEmit 2>&1
```

Expected: 0 errors.

- [ ] **Step 5: Commit**

```bash
git add frontend/src/types/events.ts frontend/src/api/events.ts frontend/src/App.tsx
git commit -m "fix(events): align frontend types with backend snake_case"
```

---

### Task 6: API 层关键修复

**Files:**
- Modify: `frontend/src/api/pipeline.ts`
- Modify: `frontend/src/api/files.ts`
- Modify: `frontend/src/api/batch.ts`
- Modify: `frontend/src/api/system.ts`
- Modify: `frontend/src/stores/useFilmstripStore.ts`
- Modify: `crates/imgcore-tui/src/commands/batch.rs`（补 stages）

- [ ] **Step 1: 修复 pipeline.addNode / duplicateNode 返回类型**

```typescript
// frontend/src/api/pipeline.ts
import type { Position } from '../types/pipeline';

export const pipelineApi = {
  // ... 其他保持不变 ...
  
  addNode: (opId: string, position: Position) =>
    api.invoke<PipelineNode>('pipeline.add_node', { opId, position }),
  
  duplicateNode: (nodeId: string, offset: Position) =>
    api.invoke<PipelineNode>('pipeline.duplicate_node', { nodeId, position: offset }),
  
  // ...
};
```

- [ ] **Step 2: 修复 files.thumbnails 返回类型**

```typescript
// frontend/src/api/files.ts
thumbnails: (fileIds: string[], size: ThumbnailSize) =>
  api.invoke<{ file_id: string; image_url: string }[]>('files.thumbnails', { fileIds, size }),
```

- [ ] **Step 3: 修复 batch.start 参数结构**

```typescript
// frontend/src/api/batch.ts
start: (presetId: string, fileIds: string[], params: BatchParams) =>
  api.invoke<string>('batch.start', { req: { presetId, fileIds, params } }),

// 补充 params 方法
params: () =>
  api.invoke<{ concurrency: number; retry_count: number; retry_delay_sec: number; on_error: string }>('batch.params'),
```

- [ ] **Step 4: 修复 system.geocode**

```typescript
// frontend/src/api/system.ts
export interface GeocodeRequest {
  mode: string;
  lat?: number;
  lon?: number;
  address?: string;
}

export const systemApi = {
  // ... 已有方法 ...
  geocode: (req: GeocodeRequest) => api.invoke('system.geocode', { req }),
};
```

- [ ] **Step 5: 修复后端 BatchFullStatus 补 stages 字段**

```rust
// crates/imgcore-tui/src/commands/batch.rs
use crate::events::StageInfo;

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
    pub stages: Vec<StageInfo>,  // 新增
}
```

- [ ] **Step 6: 修复 useFilmstripStore 中 thumbnails 处理逻辑**

```typescript
// frontend/src/stores/useFilmstripStore.ts
loadThumbnails: async (ids, size) => {
  try {
    // Phase 1: thumbnails 返回 JSON {file_id, image_url}[]
    const images = await filesApi.thumbnails(ids, size);
    const entries = new Map(get().thumbnailEntries);
    // 清理旧 blob URL
    for (const id of ids) {
      const old = entries.get(id);
      if (old?.image_url?.startsWith?.('blob:')) {
        URL.revokeObjectURL(old.image_url);
      }
    }
    ids.forEach((id, i) => {
      entries.set(id, { file_id: id, size, image_url: images[i]?.image_url ?? '' });
    });
    set({ thumbnailEntries: entries });
  } catch (e) {
    console.warn('Failed to load thumbnails:', e);
  }
},
```

- [ ] **Step 7: 编译验证 TypeScript**

```bash
cd frontend && npx tsc --noEmit 2>&1
```

Expected: 0 errors.

- [ ] **Step 8: 编译验证 Rust**

```bash
cargo build -p imgcore-tui --features tauri-backend 2>&1 | grep "^error"
```

Expected: 0 errors.

- [ ] **Step 9: Commit**

```bash
git add frontend/src/api/ frontend/src/stores/useFilmstripStore.ts crates/imgcore-tui/src/commands/batch.rs
git commit -m "fix(api): align frontend API types with backend signatures"
```

---

### Task 7: 整合验证

**Files:**
- 无代码修改

- [ ] **Step 1: 全面 Rust 编译检查**

```bash
cargo build --workspace --all-targets 2>&1 | grep -E "^error"
```

Expected: 0 errors.

- [ ] **Step 2: Rust 测试**

```bash
cargo test --workspace 2>&1 | tail -5
```

Expected: All tests pass.

- [ ] **Step 3: 前端 TypeScript 编译**

```bash
cd frontend && npx tsc --noEmit 2>&1
```

Expected: 0 errors.

- [ ] **Step 4: 前端测试**

```bash
cd frontend && npx vitest run 2>&1 | tail -10
```

Expected: All tests pass.

- [ ] **Step 5: 前端构建**

```bash
cd frontend && npx vite build 2>&1 | tail -5
```

Expected: Build succeeds.

## Task 1 Status
- Commits: 3010ca99
- cargo build -p imgcore-dag: PASS
- Notes: Added `uuid` feature `v4` to imgcore-dag Cargo.toml (was only `serde`), since new PersistedNode.id is a Uuid that needs generation. Removed `Default` impl for `PersistedEdge` (old u64-based defaults no longer apply).

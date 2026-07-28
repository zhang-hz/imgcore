# 系统性修复 Phase 1 设计规格 — 后端核心 + 事件系统 + API 层

> **版本**: 1.0
> **状态**: 设计稿
> **最后更新**: 2026-07-28
> **基于**: `docs/superpowers/reviews/` 综合审查报告 (2026-07-28)

---

## 1. 范围与目标

### 1.1 范围

Phase 1 覆盖 3 个子模块：

| 子模块 | 修复项数 | 涉及 Critical | 涉及 High |
|--------|---------|:-------------:|:---------:|
| 后端数据模型 + 持久化 | 3 项 | C1, C2, C4 | H2, H4 |
| 事件系统 | 5 项 | C5 | H1 |
| API 层 | 5 项 | — | 多类型不匹配 |

### 1.2 目标

- 消除 3 个 Critical 问题（C1, C2, C5）
- 消除 5 个 High 问题
- 后端状态可持久保存
- 事件通信正确
- API 返回类型正确

### 1.3 不在范围内

- Store 逻辑修复 → Phase 2
- 组件/CSS → Phase 3
- 测试/CI → Phase 4
- 后端桩码 → 后续 Sprint

---

## 2. 修改清单

| # | 改动 | 文件 | 严重度 |
|---|------|------|--------|
| A1 | PersistedNode.id: u64 → Uuid | `crates/imgcore-dag/src/persistence.rs` | Critical |
| A2 | 新增 label/enabled/position 一级字段 | 同上 | High |
| A3 | PersistedEdge 节点 Uuid + 端口 String | 同上 | High |
| A4 | pipeline 命令适配新类型 | `commands/pipeline.rs` | Critical |
| B1 | 15 个写命令追加 save() | `commands/*.rs` | Critical |
| B2 | 30s 自动保存 | `state.rs` | Medium |
| C1 | 前端删除 AppEvent camelCase 类型 | `types/events.ts` | Critical |
| C2 | api.listen&lt;AppEventPayload&gt; | `api/events.ts` | High |
| C3 | App.tsx 删除 as unknown as | `App.tsx` | High |
| C4 | Rust ThumbnailReady image_id → image_url | `events.rs` | High |
| C5 | Store 事件处理器类型修正 | `stores/*.ts` | High |
| D1 | addNode/duplicateNode 返回 PersistedNode | `api/pipeline.ts` + `.rs` | Critical |
| D2 | thumbnails 返回 JSON | `api/files.ts` + store | High |
| D3 | batch.start 参数包裹 | `api/batch.ts` | High |
| D4 | 补充 batch.params / system.geocode | `api/` | Medium |
| D5 | BatchFullStatus 补 stages | `commands/batch.rs` | Medium |

---

## 3. Section A: PersistedNode 数据模型重构

### 3.1 新旧结构

```rust
// 旧
pub struct PersistedNode { pub id: u64, pub op_id: String, pub params: Value }

// 新
pub struct PersistedNode {
    pub id: Uuid,
    pub op_id: String,
    pub params: Value,
    pub label: Option<String>,
    pub enabled: bool,
    pub position: Option<Position>,
}
pub struct Position { pub x: f64, pub y: f64 }
pub struct PersistedEdge {
    pub id: Uuid,
    pub src: Uuid,
    pub src_port: String,
    pub dst: Uuid,
    pub dst_port: String,
}
```

### 3.2 迁移规则

| 旧 | 新 | 方式 |
|----|----|------|
| id: u64 | id: Uuid | 后端生成 UUID |
| params._label | label: Option\<String\> | 新优先→fallback 旧 |
| params._enabled | enabled: bool | 新优先→fallback 旧 |
| params._position | position: Option\<Position\> | 统一接口 |
| src/dst: u64 | src/dst: Uuid | 与节点同步 |
| src/dst_port: u8 | src/dst_port: String | 匹配前端 |

### 3.3 受影响的 pipeline 命令

- `pipeline_get_graph` / `pipeline_load` / `pipeline_save`: 返回/接收 typed `PersistedGraph`
- `pipeline_add_node`: 返回 `PersistedNode`，接收 `op_id + position`
- `pipeline_remove_node`: node_id: Uuid
- `pipeline_rename_node`: 写 node.label
- `pipeline_toggle_node`: 写 node.enabled
- `pipeline_connect_nodes`: Uuid + String 端口
- `pipeline_set/get_params`: 跳过 `_` 前缀元字段
- `pipeline_copy/duplicate_node`: 包含完整节点数据
- `pipeline_validate`: node_id: Option\<Uuid\>

---

## 4. Section B: 持久化修复

- **方案 A**: 15 个写命令末尾调 `wrapper.0.save().await`
- **方案 B**: `start_auto_save()` 每 30s 保存（dirty 标志兜底）

流程: 命令 → 内存修改 → 释放写锁 → save() → 返回 + auto-save 兜底

---

## 5. Section C: 事件系统修复

- Rust: `ThumbnailReady { image_url: Option\<String\> }`（原 image_id）
- TS: 删除 `AppEvent` camelCase 类型，只用 `AppEventPayload`
- API: `api.listen<AppEventPayload>`
- App.tsx: 删除 `as unknown as` 转型

---

## 6. Section D: API 层关键修复

- addNode/duplicateNode 返回完整 `PersistedNode` / `PipelineNode`
- thumbnails 返回 JSON `{file_id, image_url}[]`, store 对应调整
- batch.start 参数包裹 `{req: ...}`
- 补充 batch.params / system.geocode 封装
- 后端 BatchFullStatus 补 stages

---

## 附录：验收标准

| # | 标准 | 验证方式 |
|---|------|---------|
| 1 | cargo build 通过 | 编译检查 |
| 2 | cargo test 通过 | 测试 |
| 3 | npx tsc --noEmit | 类型检查 |
| 4 | npx vite build | 构建 |
| 5 | 节点 ID 用 UUID | 代码审查 |
| 6 | 写命令后调 save() | 代码审查 |
| 7 | 事件用 AppEventPayload | 类型检查 |
| 8 | 无 as unknown as | 代码扫描 |

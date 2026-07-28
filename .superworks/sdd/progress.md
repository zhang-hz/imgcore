# Phase 1 Systematic Fix — Progress

## Task 2: Pipeline 命令适配新类型

**Status:** DONE

**Commit:** `bab81292` — `fix(pipeline): adapt all commands to new PersistedNode types`

**cargo build -p imgcore-tui --features tauri-backend:** 0 errors, 0 warnings

### Changes made to `crates/imgcore-tui/src/commands/pipeline.rs`:
- Updated imports to use `imgcore_dag::persistence::{PersistedGraph, PersistedNode, Position}`
- Removed obsolete types: `PipelineGraphResponse`, `NodeResponse`, local `Position`, `EdgeResponse`
- `pipeline_get_graph`: returns `PersistedGraph` directly instead of `serde_json::Value`
- `pipeline_set_graph`: accepts `PersistedGraph` instead of `serde_json::Value` (no manual deserialization)
- `pipeline_save`: accepts `PersistedGraph` directly, reconstructs graph for preset
- `pipeline_add_node`: returns `PersistedNode`, uses `Uuid::new_v4()` for ID, sets `label`, `enabled`, `position`
- `pipeline_remove_node`: `node_id` changed from `u64` to `Uuid`, returns error if not found
- `pipeline_rename_node`: writes `label` to top-level field instead of params `_label`
- `pipeline_toggle_node`: writes `enabled` to top-level field instead of params `_enabled`
- `pipeline_connect_nodes`: ports are `String` not `u8`, validates node existence, checks for duplicate edges
- `pipeline_disconnect_nodes`: unchanged beyond types
- `pipeline_set_params` / `pipeline_get_params`: `node_id` is `Uuid`, no `_`-prefix filtering
- `pipeline_copy_node`: returns `CopiedNodeData` with `label`, `enabled`, `position` fields
- `pipeline_duplicate_node`: simplified signature, returns `PersistedNode`
- `pipeline_execute`: simplified to pure stub
- `pipeline_validate`: `node_id` is `Option<Uuid>`, `ValidationIssue.node_id` is `Option<Uuid>`
- `pipeline_status` / `pipeline_logs`: unchanged

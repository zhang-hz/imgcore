use crate::api_err;
use crate::error::ApiResult;
use crate::events::AppEvent;
use crate::{AppStateHandle, AppStateWrapper};
use imgcore_dag::persistence::{PersistedGraph, PersistedNode, Position};
use imgcore_tasks::execution::{build_graph_from_persisted, execute_built_graph};
use imgcore_tasks::CancelToken;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{Emitter, Manager, State};
use uuid::Uuid;

pub use crate::state::PipelineRunState;

/// 当前时间（unix epoch 毫秒），pipeline 执行计时用。
pub(crate) fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

/// pipeline_execute / preview_request 共享的真实执行路径：
/// 解码（f32 域）→ 图恢复（T2a）→ 执行 → PNG 渲染缓存落盘。
/// 返回 (execution_id, image_url 绝对路径)；前端 `convertFileSrc` 转换后显示。
///
/// 注：任务执行在 `spawn_blocking` 中完成（解码/图执行为 CPU 密集，rayon 内层并行）。
pub(crate) async fn render_pipeline_for_file(
    handle: Arc<AppStateHandle>,
    app: tauri::AppHandle,
    file_id: Uuid,
    file_path: PathBuf,
    execution_id: Uuid,
) -> ApiResult<(Uuid, String)> {
    let result = tokio::task::spawn_blocking(move || -> ApiResult<String> {
        let registry = Arc::clone(&handle.registry);
        let op_registry = Arc::clone(&handle.op_registry);

        // 解码（f32 域，G6）
        let rt = tokio::runtime::Handle::current();
        let (image, _meta) = rt
            .block_on(registry.read(&file_path))
            .map_err(|e| api_err!("decode_error", format!("decode failed: {e}")))?;

        // 图恢复 + 执行
        let persisted = {
            let state = handle.state.read();
            state
                .active_pipeline
                .clone()
                .ok_or_else(|| api_err!("graph_empty", "no active pipeline"))?
        };
        let mut built = build_graph_from_persisted(&persisted, image, &op_registry)
            .map_err(|e| api_err!("graph_build_error", e.to_string()))?;
        let cancel = CancelToken::new();
        let output = execute_built_graph(&mut built, &cancel)
            .map_err(|e| api_err!("graph_build_error", format!("execute failed: {e}")))?;

        // 渲染缓存输出（PNG）
        let cache_dir = app
            .path()
            .app_data_dir()
            .map_err(|e| api_err!("internal_error", format!("app data dir: {e}")))?
            .join("render_cache");
        std::fs::create_dir_all(&cache_dir)
            .map_err(|e| api_err!("save_error", format!("create cache dir: {e}")))?;
        let out_path = cache_dir.join(format!("{execution_id}.png"));
        let meta = imgcore_meta::MetaDataBag::new();
        rt.block_on(registry.write(&out_path, &output, &meta))
            .map_err(|e| api_err!("encode_error", format!("encode failed: {e}")))?;
        tracing::info!(code = "write_done", execution_id = %execution_id,
            path = %out_path.display(), bytes = out_path.metadata().map(|m| m.len()).unwrap_or(0),
            "render cache written");
        tracing::info!(code = "preview_rendered", execution_id = %execution_id,
            image_url = %out_path.display(), "preview rendered");

        Ok(out_path.display().to_string())
    })
    .await
    .map_err(|join_err| api_err!("internal_error", format!("task join failed: {join_err}")))?;
    tracing::debug!(file_id = %file_id, execution_id = %execution_id, "pipeline render finished");
    Ok((execution_id, result?))
}

// ===== get_graph / set_graph =====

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

#[tauri::command]
pub async fn pipeline_set_graph(
    graph: PersistedGraph,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    {
        let mut state = wrapper.0.state.write();
        state.active_pipeline = Some(graph);
    }
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(Uuid::new_v4())
}

// ===== save / load =====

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
    {
        let mut state = wrapper.0.state.write();
        state.presets.push(preset);
    }
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(id)
}

#[tauri::command]
pub async fn pipeline_load(
    preset_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<PersistedGraph> {
    let state = wrapper.0.state.read();
    let preset = state
        .presets
        .iter()
        .find(|p| p.id == preset_id)
        .ok_or_else(|| {
            api_err!(
                "preset_not_found",
                format!("preset {} not found", preset_id)
            )
        })?;
    Ok(preset.graph.clone())
}

// ===== add_node / remove_node / rename_node / toggle_node =====

#[tauri::command]
pub async fn pipeline_add_node(
    op_id: String,
    position: Option<Position>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<PersistedNode> {
    let node = {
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
        node
    };
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(node)
}

#[tauri::command]
pub async fn pipeline_remove_node(
    node_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    {
        let mut state = wrapper.0.state.write();
        let pipeline = state
            .active_pipeline
            .as_mut()
            .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;

        let before = pipeline.nodes.len();
        pipeline.nodes.retain(|n| n.id != node_id);
        if pipeline.nodes.len() == before {
            return Err(api_err!(
                "node_not_found",
                format!("node {} not found", node_id)
            ));
        }
        pipeline
            .edges
            .retain(|e| e.src != node_id && e.dst != node_id);
    }
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(())
}

#[tauri::command]
pub async fn pipeline_rename_node(
    node_id: Uuid,
    label: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    {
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
        node.label = Some(label);
    }
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(())
}

#[tauri::command]
pub async fn pipeline_toggle_node(
    node_id: Uuid,
    enabled: bool,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    {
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
        node.enabled = enabled;
    }
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(())
}

// ===== connect / disconnect =====

#[tauri::command]
pub async fn pipeline_connect_nodes(
    source_node: Uuid,
    source_port: String,
    target_node: Uuid,
    target_port: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<String> {
    let edge_id = {
        let mut state = wrapper.0.state.write();
        let pipeline = state
            .active_pipeline
            .as_mut()
            .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;

        if !pipeline.nodes.iter().any(|n| n.id == source_node) {
            return Err(api_err!(
                "not_found",
                format!("source node {} not found", source_node)
            ));
        }
        if !pipeline.nodes.iter().any(|n| n.id == target_node) {
            return Err(api_err!(
                "not_found",
                format!("target node {} not found", target_node)
            ));
        }
        if pipeline.edges.iter().any(|e| {
            e.src == source_node
                && e.dst == target_node
                && e.src_port == source_port
                && e.dst_port == target_port
        }) {
            return Err(api_err!("duplicate_edge", "edge already exists"));
        }
        // B4：落边前做 DAG 环检测（Kahn）；成环则拒绝并返回 cycle_detected。
        if pipeline.would_create_cycle(source_node, target_node) {
            return Err(api_err!(
                "cycle_detected",
                format!(
                    "edge {} -> {} would create a cycle",
                    source_node, target_node
                )
            ));
        }

        let edge_id = Uuid::new_v4();
        pipeline
            .edges
            .push(imgcore_dag::persistence::PersistedEdge {
                id: edge_id,
                src: source_node,
                src_port: source_port,
                dst: target_node,
                dst_port: target_port,
            });

        edge_id
    };
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(edge_id.to_string())
}

#[tauri::command]
pub async fn pipeline_disconnect_nodes(
    edge_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    {
        let mut state = wrapper.0.state.write();
        let pipeline = state
            .active_pipeline
            .as_mut()
            .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
        let pos = pipeline
            .edges
            .iter()
            .position(|e| e.id == edge_id)
            .ok_or_else(|| api_err!("edge_not_found", format!("edge {} not found", edge_id)))?;
        pipeline.edges.remove(pos);
    }
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(())
}

// ===== set_params / get_params =====

#[tauri::command]
pub async fn pipeline_set_params(
    node_id: Uuid,
    params: std::collections::HashMap<String, serde_json::Value>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    {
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
        if let Some(obj) = node.params.as_object_mut() {
            for (k, v) in params {
                obj.insert(k, v);
            }
        }
    }
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(())
}

#[tauri::command]
pub async fn pipeline_get_params(
    node_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<std::collections::HashMap<String, serde_json::Value>> {
    let state = wrapper.0.state.read();
    let pipeline = state
        .active_pipeline
        .as_ref()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    let node = pipeline
        .nodes
        .iter()
        .find(|n| n.id == node_id)
        .ok_or_else(|| api_err!("node_not_found", format!("node {} not found", node_id)))?;
    let mut result = std::collections::HashMap::new();
    if let Some(obj) = node.params.as_object() {
        for (k, v) in obj {
            result.insert(k.clone(), v.clone());
        }
    }
    Ok(result)
}

// ===== copy_node / duplicate_node =====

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
    let pipeline = state
        .active_pipeline
        .as_ref()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    let node = pipeline
        .nodes
        .iter()
        .find(|n| n.id == node_id)
        .ok_or_else(|| api_err!("node_not_found", format!("node {} not found", node_id)))?;
    Ok(CopiedNodeData {
        op_id: node.op_id.clone(),
        params: node.params.clone(),
        label: node.label.clone(),
        enabled: node.enabled,
        position: node.position.clone(),
    })
}

#[tauri::command]
pub async fn pipeline_duplicate_node(
    node_id: Uuid,
    position: Option<Position>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<PersistedNode> {
    let new_node = {
        let mut state = wrapper.0.state.write();
        let pipeline = state
            .active_pipeline
            .as_mut()
            .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
        let source = pipeline
            .nodes
            .iter()
            .find(|n| n.id == node_id)
            .ok_or_else(|| api_err!("node_not_found", format!("node {} not found", node_id)))?;

        let new_node = PersistedNode {
            id: Uuid::new_v4(),
            op_id: source.op_id.clone(),
            params: source.params.clone(),
            label: source.label.clone(),
            enabled: source.enabled,
            position,
        };
        pipeline.nodes.push(new_node.clone());
        new_node
    };
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(new_node)
}

// ===== execute =====

#[tauri::command]
pub async fn pipeline_execute(
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    // 1. 校验
    let (file_id, file_path) = {
        let state = wrapper.0.state.read();
        let pipeline = state
            .active_pipeline
            .as_ref()
            .ok_or_else(|| api_err!("graph_empty", "no active pipeline to execute"))?;
        if pipeline.nodes.is_empty() {
            return Err(api_err!("graph_empty", "pipeline graph is empty"));
        }
        // 活动文件：前端 files_select 写入 AppState.active_file_id
        let file = state
            .active_file()
            .ok_or_else(|| api_err!("no_active_file", "no active file to execute"))?;
        (file.id, file.path.clone())
    };

    let execution_id = Uuid::new_v4();
    {
        let mut ps = wrapper.0.pipeline_state.write();
        ps.state = "running".into();
        ps.execution_id = Some(execution_id);
        ps.started_at = Some(now_ms());
        ps.error_summary = None;
    }

    // 2. 事件：recomputing（T4 完成后事件体补 logs 增量字段——见 spec §16；
    //    实现方式：与 batch_progress 相同，从 log_buffer.drain_since(last_seq) 取增量）
    let _ = app.emit(
        "app_event",
        AppEvent::PreviewUpdated {
            node_id: Uuid::nil(),
            image_id: file_id,
            status: "recomputing".into(),
            image_url: None,
        },
    );

    // 3. 后台执行（spawn_blocking + rayon 内层并行；真实状态机由执行结果驱动）
    let handle = wrapper.0.clone();
    tokio::spawn(async move {
        let result = render_pipeline_for_file(
            handle.clone(),
            app.clone(),
            file_id,
            file_path,
            execution_id,
        )
        .await;
        match result {
            Ok((_eid, path)) => {
                let mut ps = handle.pipeline_state.write();
                ps.state = "done".into();
                ps.finished_at = Some(now_ms());
                let _ = app.emit(
                    "app_event",
                    AppEvent::PreviewUpdated {
                        node_id: Uuid::nil(),
                        image_id: file_id,
                        status: "ok".into(),
                        image_url: Some(path),
                    },
                );
            }
            Err(e) => {
                let mut ps = handle.pipeline_state.write();
                ps.state = "error".into();
                ps.finished_at = Some(now_ms());
                ps.error_summary = Some(e.message.clone());
                let _ = app.emit(
                    "app_event",
                    AppEvent::PreviewUpdated {
                        node_id: Uuid::nil(),
                        image_id: file_id,
                        status: "error".into(),
                        image_url: None,
                    },
                );
            }
        }
    });

    Ok(serde_json::json!({ "execution_id": execution_id }))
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
    pub node_id: Option<Uuid>,
    pub message: String,
    pub code: String,
}

#[tauri::command]
pub async fn pipeline_validate(
    node_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<ValidationResult> {
    let state = wrapper.0.state.read();
    let graph = match &state.active_pipeline {
        Some(g) => g,
        None => {
            return Ok(ValidationResult {
                valid: true,
                issues: vec![],
            })
        }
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
    let (node_count, edge_count) = match &state.active_pipeline {
        Some(g) => (g.nodes.len(), g.edges.len()),
        None => (0, 0),
    };
    let ps = wrapper.0.pipeline_state.read();
    let execution_time_ms = match (ps.started_at, ps.finished_at) {
        (Some(s), Some(f)) => Some((f - s) as u64),
        (Some(s), None) if ps.state == "running" => Some((now_ms() - s) as u64),
        _ => None,
    };
    Ok(PipelineStatusResponse {
        state: ps.state.clone(),
        node_count,
        edge_count,
        execution_time_ms,
        error_summary: ps.error_summary.clone(),
    })
}

#[tauri::command]
pub async fn pipeline_logs(
    wrapper: State<'_, AppStateWrapper>,
    max_count: Option<u32>,
) -> ApiResult<Vec<serde_json::Value>> {
    // 按当前执行的 execution_id 过滤日志环；无执行 → 空列表。
    let execution_id = wrapper.0.pipeline_state.read().execution_id;
    let Some(execution_id) = execution_id else {
        return Ok(vec![]);
    };
    let max = max_count.unwrap_or(50) as usize;
    let entries = wrapper.0.log_buffer.by_execution(execution_id, max);
    let mut out = Vec::with_capacity(entries.len());
    for entry in entries {
        out.push(
            serde_json::to_value(entry)
                .map_err(|e| api_err!("internal_error", format!("log serialize: {e}")))?,
        );
    }
    Ok(out)
}

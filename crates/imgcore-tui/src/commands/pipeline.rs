use crate::api_err;
use crate::error::ApiResult;
use crate::events::AppEvent;
use crate::AppStateWrapper;
use imgcore_dag::persistence::{PersistedGraph, PersistedNode, Position};
use serde::Serialize;
use tauri::{Emitter, State};
use std::sync::atomic::Ordering;
use uuid::Uuid;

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
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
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
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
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
        .ok_or_else(|| api_err!("preset_not_found", format!("preset {} not found", preset_id)))?;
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
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(node)
}

#[tauri::command]
pub async fn pipeline_remove_node(
    node_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    {
        let mut state = wrapper.0.state.write();
        let pipeline = state.active_pipeline.as_mut()
            .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;

        let before = pipeline.nodes.len();
        pipeline.nodes.retain(|n| n.id != node_id);
        if pipeline.nodes.len() == before {
            return Err(api_err!("node_not_found", format!("node {} not found", node_id)));
        }
        pipeline.edges.retain(|e| e.src != node_id && e.dst != node_id);
    }
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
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
        let pipeline = state.active_pipeline.as_mut()
            .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
        let node = pipeline.nodes.iter_mut()
            .find(|n| n.id == node_id)
            .ok_or_else(|| api_err!("node_not_found", format!("node {} not found", node_id)))?;
        node.label = Some(label);
    }
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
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
        let pipeline = state.active_pipeline.as_mut()
            .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
        let node = pipeline.nodes.iter_mut()
            .find(|n| n.id == node_id)
            .ok_or_else(|| api_err!("node_not_found", format!("node {} not found", node_id)))?;
        node.enabled = enabled;
    }
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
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

        edge_id
    };
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(edge_id.to_string())
}

#[tauri::command]
pub async fn pipeline_disconnect_nodes(
    edge_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    {
        let mut state = wrapper.0.state.write();
        let pipeline = state.active_pipeline.as_mut()
            .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
        let pos = pipeline.edges.iter().position(|e| e.id == edge_id)
            .ok_or_else(|| api_err!("edge_not_found", format!("edge {} not found", edge_id)))?;
        pipeline.edges.remove(pos);
    }
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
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
        let pipeline = state.active_pipeline.as_mut()
            .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
        let node = pipeline.nodes.iter_mut()
            .find(|n| n.id == node_id)
            .ok_or_else(|| api_err!("node_not_found", format!("node {} not found", node_id)))?;
        if let Some(obj) = node.params.as_object_mut() {
            for (k, v) in params {
                obj.insert(k, v);
            }
        }
    }
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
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
    let pipeline = state.active_pipeline.as_ref()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    let node = pipeline.nodes.iter()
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
        let pipeline = state.active_pipeline.as_mut()
            .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
        let source = pipeline.nodes.iter()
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
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(new_node)
}

// ===== execute =====

#[tauri::command]
pub async fn pipeline_execute(
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    {
        let state = wrapper.0.state.read();
        state.active_pipeline.as_ref()
            .ok_or_else(|| api_err!("graph_empty", "no active pipeline to execute"))?;
    }
    let _ = app.emit("app_event", AppEvent::PreviewUpdated {
        node_id: Uuid::nil(),
        image_id: Uuid::nil(),
        status: "recomputing".into(),
        image_url: None,
    });
    // keep mock execution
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

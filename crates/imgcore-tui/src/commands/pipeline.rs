use crate::api_err;
use crate::error::ApiResult;
use crate::AppStateWrapper;
use imgcore_dag::PersistedGraph;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tauri::{Emitter, State};
use uuid::Uuid;

// ===== get_graph / set_graph (新增) =====

#[derive(Serialize)]
pub struct PipelineGraphResponse {
    pub nodes: Vec<serde_json::Value>,
    pub edges: Vec<serde_json::Value>,
    pub metadata: serde_json::Value,
}

#[tauri::command]
pub async fn pipeline_get_graph(
    pipeline_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    let state = wrapper.0.state.read();
    match &state.active_pipeline {
        Some(graph) => serde_json::to_value(graph)
            .map_err(|e| api_err!("serialize_error", e.to_string())),
        None => Ok(serde_json::json!({"nodes": [], "edges": [], "metadata": {}})),
    }
}

#[tauri::command]
pub async fn pipeline_set_graph(
    graph: serde_json::Value,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let persisted: PersistedGraph = serde_json::from_value(graph)
        .map_err(|e| api_err!("invalid_graph", e.to_string()))?;
    let mut state = wrapper.0.state.write();
    state.active_pipeline = Some(persisted);
    Ok(Uuid::new_v4())
}

// ===== save / load =====

#[tauri::command]
pub async fn pipeline_save(
    name: String,
    description: Option<String>,
    graph: serde_json::Value,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let persisted: PersistedGraph = serde_json::from_value(graph)
        .map_err(|e| api_err!("invalid_graph", e.to_string()))?;
    let now = chrono::Utc::now().timestamp();
    let preset = imgcore_state::Preset {
        id: Uuid::new_v4(),
        name,
        graph: persisted,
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

#[tauri::command]
pub async fn pipeline_load(
    preset_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    let state = wrapper.0.state.read();
    let preset = state
        .presets
        .iter()
        .find(|p| p.id == preset_id)
        .ok_or_else(|| api_err!("not_found", format!("preset {} not found", preset_id)))?;
    serde_json::to_value(&preset.graph)
        .map_err(|e| api_err!("serialize_error", e.to_string()))
}

// ===== add_node / remove_node / rename_node / toggle_node =====

#[derive(Serialize)]
pub struct NodeResponse {
    pub id: u64,
    pub op_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

#[tauri::command]
pub async fn pipeline_add_node(
    op_id: String,
    position: Option<Position>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<NodeResponse> {
    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .get_or_insert_with(PersistedGraph::default);
    let next_id = pipeline.nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1;
    let mut params = serde_json::json!({});
    if let Some(pos) = position {
        if let Some(map) = params.as_object_mut() {
            map.insert("_position".to_string(), serde_json::json!({"x": pos.x, "y": pos.y}));
        }
    }
    pipeline.nodes.push(imgcore_dag::persistence::PersistedNode {
        id: next_id,
        op_id: op_id.clone(),
        params,
    });
    Ok(NodeResponse { id: next_id, op_id })
}

#[tauri::command]
pub async fn pipeline_remove_node(
    node_id: u64,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    pipeline.nodes.retain(|n| n.id != node_id);
    pipeline.edges.retain(|e| e.src != node_id && e.dst != node_id);
    Ok(())
}

#[tauri::command]
pub async fn pipeline_rename_node(
    node_id: u64,
    label: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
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
    if let serde_json::Value::Object(ref mut map) = node.params {
        map.insert("_label".to_string(), serde_json::Value::String(label));
    } else {
        let mut map = serde_json::Map::new();
        map.insert("_label".to_string(), serde_json::Value::String(label));
        node.params = serde_json::Value::Object(map);
    }
    Ok(())
}

#[tauri::command]
pub async fn pipeline_toggle_node(
    node_id: u64,
    enabled: bool,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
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
    if let serde_json::Value::Object(ref mut map) = node.params {
        map.insert("_enabled".to_string(), serde_json::Value::Bool(enabled));
    } else {
        let mut map = serde_json::Map::new();
        map.insert("_enabled".to_string(), serde_json::Value::Bool(enabled));
        node.params = serde_json::Value::Object(map);
    }
    Ok(())
}

// ===== connect / disconnect =====

#[derive(Serialize)]
pub struct EdgeResponse {
    pub source_node: u64,
    pub source_port: u8,
    pub target_node: u64,
    pub target_port: u8,
}

#[tauri::command]
pub async fn pipeline_connect_nodes(
    source_node: u64,
    source_port: String,
    target_node: u64,
    target_port: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<EdgeResponse> {
    let source_port_u8: u8 = source_port.parse().map_err(|_| api_err!("invalid_port", "source_port must be a number"))?;
    let target_port_u8: u8 = target_port.parse().map_err(|_| api_err!("invalid_port", "target_port must be a number"))?;

    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;

    if !pipeline.nodes.iter().any(|n| n.id == source_node) {
        return Err(api_err!("not_found", format!("source node {} not found", source_node)));
    }
    if !pipeline.nodes.iter().any(|n| n.id == target_node) {
        return Err(api_err!("not_found", format!("target node {} not found", target_node)));
    }
    if pipeline.edges.iter().any(|e| e.src == source_node && e.src_port == source_port_u8 && e.dst == target_node && e.dst_port == target_port_u8) {
        return Err(api_err!("duplicate_edge", "edge already exists"));
    }

    pipeline.edges.push(imgcore_dag::persistence::PersistedEdge {
        src: source_node,
        src_port: source_port_u8,
        dst: target_node,
        dst_port: target_port_u8,
    });

    Ok(EdgeResponse { source_node, source_port: source_port_u8, target_node, target_port: target_port_u8 })
}

/// Disconnects an edge by its Vec index in the `pipeline.edges` list.
///
/// **Limitation:** `edge_id` is used as a `Vec` index, so removing edges
/// earlier in the list shifts later indices. React Flow's edge IDs happen to
/// map to Vec positions in the current model, but this is fragile — if edges
/// are ever added/removed out of order, the index will be wrong.
#[tauri::command]
pub async fn pipeline_disconnect_nodes(
    edge_id: u64,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;

    if edge_id as usize >= pipeline.edges.len() {
        return Err(api_err!("edge_not_found", "edge not found"));
    }
    pipeline.edges.remove(edge_id as usize);
    Ok(())
}

// ===== set_params / get_params =====

#[tauri::command]
pub async fn pipeline_set_params(
    node_id: u64,
    params: HashMap<String, serde_json::Value>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    if let Some(ref mut graph) = state.active_pipeline {
        for node in &mut graph.nodes {
            if node.id == node_id {
                if let Some(obj) = node.params.as_object_mut() {
                    for (k, v) in params {
                        if !k.starts_with('_') {
                            obj.insert(k, v);
                        }
                    }
                }
                return Ok(());
            }
        }
        Err(api_err!("node_not_found", format!("node {} not found", node_id)))
    } else {
        Err(api_err!("graph_empty", "no active pipeline"))
    }
}

#[tauri::command]
pub async fn pipeline_get_params(
    node_id: u64,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<HashMap<String, serde_json::Value>> {
    let state = wrapper.0.state.read();
    if let Some(ref graph) = state.active_pipeline {
        for node in &graph.nodes {
            if node.id == node_id {
                if let Some(obj) = node.params.as_object() {
                    let mut result = HashMap::new();
                    for (k, v) in obj {
                        if !k.starts_with('_') {
                            result.insert(k.clone(), v.clone());
                        }
                    }
                    return Ok(result);
                }
                return Ok(HashMap::new());
            }
        }
        Err(api_err!("node_not_found", format!("node {} not found", node_id)))
    } else {
        Err(api_err!("graph_empty", "no active pipeline"))
    }
}

// ===== copy_node / duplicate_node =====

#[derive(Serialize)]
pub struct CopiedNodeData {
    pub op_id: String,
    pub params: serde_json::Value,
}

#[tauri::command]
pub async fn pipeline_copy_node(
    node_id: u64,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<CopiedNodeData> {
    let state = wrapper.0.state.read();
    if let Some(ref graph) = state.active_pipeline {
        for node in &graph.nodes {
            if node.id == node_id {
                return Ok(CopiedNodeData {
                    op_id: node.op_id.clone(),
                    params: node.params.clone(),
                });
            }
        }
        Err(api_err!("node_not_found", format!("node {} not found", node_id)))
    } else {
        Err(api_err!("graph_empty", "no active pipeline"))
    }
}

#[tauri::command]
pub async fn pipeline_duplicate_node(
    source_node_id: u64,
    position_x: Option<f64>,
    position_y: Option<f64>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    let _ = (position_x, position_y);
    let mut state = wrapper.0.state.write();
    if let Some(ref mut graph) = state.active_pipeline {
        let source = graph.nodes.iter()
            .find(|n| n.id == source_node_id)
            .ok_or_else(|| api_err!("node_not_found", ""))?
            .clone();
        let new_id = graph.nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1;
        let mut new_params = source.params.clone();
        if let Some(obj) = new_params.as_object_mut() {
            obj.insert("_position_x".to_string(), serde_json::json!(position_x));
            obj.insert("_position_y".to_string(), serde_json::json!(position_y));
        }
        graph.nodes.push(imgcore_dag::persistence::PersistedNode {
            id: new_id,
            op_id: source.op_id,
            params: new_params,
        });
        Ok(serde_json::json!({"id": new_id}))
    } else {
        Err(api_err!("graph_empty", "no active pipeline"))
    }
}

// ===== execute =====

#[tauri::command]
pub async fn pipeline_execute(
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    let exec_id = Uuid::new_v4();
    let graph_snapshot = {
        let state = wrapper.0.state.read();
        state.active_pipeline.clone()
    };

    let _graph = graph_snapshot.ok_or_else(|| api_err!("graph_empty", "no active pipeline to execute"))?;

    let _ = app.emit("app_event", serde_json::json!({
        "kind": "preview_updated",
        "node_id": Uuid::nil(),
        "image_id": Uuid::nil(),
        "status": "recomputing",
        "image_url": null,
    }));

    let app_clone = app.clone();
    tokio::spawn(async move {
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        let _ = app_clone.emit("app_event", serde_json::json!({
            "kind": "preview_updated",
            "node_id": Uuid::nil(),
            "image_id": Uuid::nil(),
            "status": "ok",
            "image_url": null,
        }));
    });

    Ok(serde_json::json!({"execution_id": exec_id}))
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
    pub node_id: Option<u64>,
    pub message: String,
    pub code: String,
}

#[tauri::command]
pub async fn pipeline_validate(
    node_id: Option<u64>,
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

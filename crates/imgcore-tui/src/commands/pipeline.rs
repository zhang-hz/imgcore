use crate::api_err;
use crate::error::ApiResult;
use crate::state::AppStateWrapper;
use imgcore_dag::persistence::{PersistedEdge, PersistedNode};
use imgcore_dag::PersistedGraph;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tauri::{Emitter, State};
use uuid::Uuid;

// ---------------------------------------------------------------------------
// Task 4.1: pipeline.save / pipeline.load
// ---------------------------------------------------------------------------

#[derive(Serialize)]
pub struct PipelineSummary {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub node_count: usize,
    pub created_at: i64,
    pub modified_at: i64,
}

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

// ---------------------------------------------------------------------------
// Task 4.2: pipeline.add_node
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct AddNodeRequest {
    pub op_id: String,
    pub params: Option<serde_json::Value>,
}

#[derive(Serialize)]
pub struct NodeResponse {
    pub id: u64,
    pub op_id: String,
}

#[tauri::command]
pub async fn pipeline_add_node(
    req: AddNodeRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<NodeResponse> {
    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .get_or_insert_with(PersistedGraph::default);
    let next_id = pipeline.nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1;
    pipeline.nodes.push(PersistedNode {
        id: next_id,
        op_id: req.op_id.clone(),
        params: req.params.unwrap_or(serde_json::Value::Null),
    });
    Ok(NodeResponse {
        id: next_id,
        op_id: req.op_id,
    })
}

// ---------------------------------------------------------------------------
// Task 4.3: pipeline.remove_node / pipeline.rename_node / pipeline.toggle_node
// ---------------------------------------------------------------------------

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
    pipeline
        .edges
        .retain(|e| e.src != node_id && e.dst != node_id);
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
    // Store label as metadata in params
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
        map.insert(
            "_enabled".to_string(),
            serde_json::Value::Bool(enabled),
        );
        node.params = serde_json::Value::Object(map);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Task 4.4: pipeline.connect_nodes / pipeline.disconnect_nodes
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct ConnectNodesRequest {
    pub source_node: u64,
    pub source_port: u8,
    pub target_node: u64,
    pub target_port: u8,
}

#[derive(Serialize)]
pub struct EdgeResponse {
    pub source_node: u64,
    pub source_port: u8,
    pub target_node: u64,
    pub target_port: u8,
}

#[tauri::command]
pub async fn pipeline_connect_nodes(
    req: ConnectNodesRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<EdgeResponse> {
    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;

    // Validate source node exists
    if !pipeline.nodes.iter().any(|n| n.id == req.source_node) {
        return Err(api_err!(
            "not_found",
            format!("source node {} not found", req.source_node)
        ));
    }
    // Validate target node exists
    if !pipeline.nodes.iter().any(|n| n.id == req.target_node) {
        return Err(api_err!(
            "not_found",
            format!("target node {} not found", req.target_node)
        ));
    }
    // Check for duplicate edge
    if pipeline
        .edges
        .iter()
        .any(|e| e.src == req.source_node && e.src_port == req.source_port && e.dst == req.target_node && e.dst_port == req.target_port)
    {
        return Err(api_err!("duplicate_edge", "edge already exists"));
    }
    // TODO: Cycle detection via topological sort

    pipeline.edges.push(PersistedEdge {
        src: req.source_node,
        src_port: req.source_port,
        dst: req.target_node,
        dst_port: req.target_port,
    });

    Ok(EdgeResponse {
        source_node: req.source_node,
        source_port: req.source_port,
        target_node: req.target_node,
        target_port: req.target_port,
    })
}

#[tauri::command]
pub async fn pipeline_disconnect_nodes(
    source_node: u64,
    source_port: u8,
    target_node: u64,
    target_port: u8,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    let pipeline = state
        .active_pipeline
        .as_mut()
        .ok_or_else(|| api_err!("no_active_pipeline", "no active pipeline"))?;
    let len_before = pipeline.edges.len();
    pipeline.edges.retain(|e| {
        !(e.src == source_node
            && e.src_port == source_port
            && e.dst == target_node
            && e.dst_port == target_port)
    });
    if pipeline.edges.len() == len_before {
        return Err(api_err!("edge_not_found", "edge not found"));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Task 4.5: pipeline.set_params / pipeline.get_params
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct SetParamsRequest {
    pub node_id: u64,
    pub params: HashMap<String, serde_json::Value>,
}

#[tauri::command]
pub async fn pipeline_set_params(
    req: SetParamsRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    if let Some(ref mut graph) = state.active_pipeline {
        for node in &mut graph.nodes {
            if node.id == req.node_id {
                if let Some(obj) = node.params.as_object_mut() {
                    for (k, v) in req.params {
                        obj.insert(k, v);
                    }
                }
                return Ok(());
            }
        }
        Err(api_err!("node_not_found", format!("node {} not found", req.node_id)))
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

// ---------------------------------------------------------------------------
// Task 4.6: pipeline.copy_node / pipeline.duplicate_node
// ---------------------------------------------------------------------------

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

#[derive(Deserialize)]
pub struct DuplicateNodeRequest {
    pub source_node_id: u64,
    pub position_x: f64,
    pub position_y: f64,
}

#[tauri::command]
pub async fn pipeline_duplicate_node(
    req: DuplicateNodeRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    let mut state = wrapper.0.state.write();
    if let Some(ref mut graph) = state.active_pipeline {
        let source = graph.nodes.iter()
            .find(|n| n.id == req.source_node_id)
            .ok_or_else(|| api_err!("node_not_found", ""))?
            .clone();
        let new_id = graph.nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1;
        let new_node = PersistedNode {
            id: new_id,
            op_id: source.op_id,
            params: source.params,
        };
        graph.nodes.push(new_node);
        Ok(serde_json::json!({"id": new_id}))
    } else {
        Err(api_err!("graph_empty", "no active pipeline"))
    }
}

// ---------------------------------------------------------------------------
// Task 4.7: pipeline.execute
// ---------------------------------------------------------------------------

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

    // Emit recomputing event
    let _ = app.emit("app_event", serde_json::json!({
        "kind": "preview_updated",
        "node_id": Uuid::nil(),
        "image_id": Uuid::nil(),
        "status": "recomputing",
        "image_url": null,
    }));

    // Spawn async execution (simplified - delegate to imgcore-dag executor)
    let app_clone = app.clone();
    tokio::spawn(async move {
        // TODO: actual DAG execution via imgcore-dag engine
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

// ---------------------------------------------------------------------------
// Task 4.8: pipeline.validate
// ---------------------------------------------------------------------------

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

    // Check that all edges reference valid nodes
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

    // If specific node_id requested, also check only that node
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

// ---------------------------------------------------------------------------
// Task 4.9: pipeline.status + pipeline.logs
// ---------------------------------------------------------------------------

#[derive(Serialize)]
pub struct PipelineStatus {
    pub state: String,
    pub node_count: usize,
    pub edge_count: usize,
    pub execution_time_ms: Option<u64>,
    pub error_summary: Option<String>,
}

#[tauri::command]
pub async fn pipeline_status(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<PipelineStatus> {
    let state = wrapper.0.state.read();
    match &state.active_pipeline {
        Some(graph) => Ok(PipelineStatus {
            state: "idle".into(),
            node_count: graph.nodes.len(),
            edge_count: graph.edges.len(),
            execution_time_ms: None,
            error_summary: None,
        }),
        None => Ok(PipelineStatus {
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

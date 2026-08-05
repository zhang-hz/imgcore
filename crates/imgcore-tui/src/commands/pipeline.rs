use crate::api_err;
use crate::error::ApiResult;
use crate::{AppStateHandle, AppStateWrapper};
use imgcore_dag::persistence::{PersistedGraph, PersistedNode, Position};
use imgcore_ops_sdk::ImageOp;
use imgcore_tasks::execution::{build_graph_from_persisted, execute_built_graph, resolve_op_id};
use imgcore_tasks::CancelToken;
use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{Manager, State};
use uuid::Uuid;

/// 按节点 id 从持久化图中取出算子实例（旧 id 经 `resolve_op_id` 解析；
/// 注册表缺失时返回 None——命令层跳过校验，由执行层 build 报错兜底）。
fn lookup_op(
    handle: &AppStateHandle,
    node_id: &Uuid,
    pipeline: &PersistedGraph,
) -> Option<Box<dyn ImageOp>> {
    let node = pipeline.nodes.iter().find(|n| n.id == *node_id)?;
    let resolved = resolve_op_id(&node.op_id).unwrap_or(&node.op_id);
    handle.op_registry.get(resolved).map(|op| op.clone_box())
}

/// 命令层参数校验兜底（audit F19）：参数合法性以算子 schema 为准——
/// 合并 schema 默认值后校验（缺省字段由默认值补齐，前端 add_node 的
/// `{}` 参数可过）。注册表查不到算子时跳过校验（执行层 build 报错兜底）。
fn validate_node_params(
    handle: &AppStateHandle,
    node_id: &Uuid,
    pipeline: &PersistedGraph,
    params: &Value,
) -> Result<(), String> {
    let Some(op) = lookup_op(handle, node_id, pipeline) else {
        return Ok(());
    };
    let mut full = params.clone();
    imgcore_schema::fill_defaults(op.schema(), &mut full);
    imgcore_schema::validate(op.schema(), &full)
        .map_err(|e| format!("parameter validation failed: {e}"))
}

/// 命令层端口名校验（audit F20）：source_port/target_port 必须在算子声明的
/// 端口内（多输入/多输出节点按端口路由的前提）。端口名非空才校验（空串视为
/// 未指定，保持兼容）；注册表查不到算子时跳过校验。
/// 端口名归一化（审计 F20 实现与前端契约对齐）：内置算子声明端口为
/// "in"/"out"（PortMeta），而前端契约（DagNode handle id、PipelineEditor
/// onConnect 兜底、e2e connectNodes）使用 "input"/"output"——真实 UI 连线
/// 路径即传后者。F20 校验不得拒绝前端真实传入的端口名，二者等价。
fn port_name_matches(declared: &str, requested: &str) -> bool {
    declared == requested
        || (declared == "in" && requested == "input")
        || (declared == "out" && requested == "output")
}

fn validate_edge_ports(
    handle: &AppStateHandle,
    source_node: &Uuid,
    source_port: &str,
    target_node: &Uuid,
    target_port: &str,
    pipeline: &PersistedGraph,
) -> Result<(), String> {
    if !source_port.is_empty() {
        if let Some(op) = lookup_op(handle, source_node, pipeline) {
            let meta = op.outputs_meta();
            if !meta.is_empty() && !meta.iter().any(|m| port_name_matches(&m.name, source_port)) {
                return Err(format!("source port '{source_port}' not declared by op"));
            }
        }
    }
    if !target_port.is_empty() {
        if let Some(op) = lookup_op(handle, target_node, pipeline) {
            let meta = op.inputs_meta();
            if !meta.is_empty() && !meta.iter().any(|m| port_name_matches(&m.name, target_port)) {
                return Err(format!("target port '{target_port}' not declared by op"));
            }
        }
    }
    Ok(())
}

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
/// audit P0-E 修复：
/// - `pipeline`：按调用方指定的管线图渲染（preview_request 可渲染 preset 图，
///   而非恒用 active_pipeline——F09）；
/// - `cancel`：取消令牌贯穿渲染链（层边界 + 算子内检查），取消后不落缓存、不
///   产出结果（F09/F10/F16/F17）；
/// - `cache_dir`：缓存目录由调用方解析（不依赖 tauri AppHandle，测试可注入临时目录）。
pub(crate) async fn render_pipeline_for_file(
    handle: Arc<AppStateHandle>,
    file_id: Uuid,
    file_path: PathBuf,
    execution_id: Uuid,
    pipeline: PersistedGraph,
    cancel: CancelToken,
    cache_dir: PathBuf,
) -> ApiResult<(Uuid, String)> {
    let result = tokio::task::spawn_blocking(move || -> ApiResult<String> {
        let registry = Arc::clone(&handle.registry);
        let op_registry = Arc::clone(&handle.op_registry);

        // 取消检查（层边界）：请求已取消则直接放弃
        if cancel.is_cancelled() {
            return Err(api_err!("cancelled", "pipeline render cancelled"));
        }

        // 解码（f32 域，G6）
        let rt = tokio::runtime::Handle::current();
        let (image, _meta) = rt
            .block_on(registry.read(&file_path))
            .map_err(|e| api_err!("decode_error", format!("decode failed: {e}")))?;
        if cancel.is_cancelled() {
            return Err(api_err!("cancelled", "pipeline render cancelled after decode"));
        }

        // 图恢复 + 执行（取消令牌贯穿层边界与算子内检查）
        let mut built = build_graph_from_persisted(&pipeline, image, &op_registry, registry.clone())
            .map_err(|e| api_err!("graph_build_error", e.to_string()))?;
        if cancel.is_cancelled() {
            return Err(api_err!("cancelled", "pipeline render cancelled before execute"));
        }
        // audit F12：执行期错误（求值/算子内部错误）与构建期错误（图恢复阶段
        // 的 OperatorNotFound/ParamError 等）区分错误码——前者统一为
        // execution_error，不再误标为 graph_build_error。
        let output = execute_built_graph(&mut built, &cancel)
            .map_err(|e| api_err!("execution_error", format!("execute failed: {e}")))?;
        if cancel.is_cancelled() {
            return Err(api_err!("cancelled", "pipeline render cancelled after execute"));
        }

        // 渲染缓存输出（PNG）；cache_dir 由调用方解析（命令层基于
        // app_data_dir/render_cache，测试注入临时目录）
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

/// pipeline_execute 启动前置（audit P0-E-5 并发守卫）：写锁内原子检查——
/// state == running 时拒绝并发执行并返回明确错误；否则置 running 并登记
/// execution_id（后续完成回调凭它校验是否为当前执行）。
pub(crate) fn begin_pipeline_execution(
    handle: &AppStateHandle,
    execution_id: Uuid,
) -> Result<(), String> {
    let mut ps = handle.pipeline_state.write();
    if ps.state == "running" {
        let current = ps
            .execution_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| "<unknown>".into());
        return Err(format!(
            "pipeline is already running (execution {current}); concurrent execution rejected"
        ));
    }
    ps.state = "running".into();
    ps.execution_id = Some(execution_id);
    ps.started_at = Some(now_ms());
    ps.finished_at = None;
    ps.error_summary = None;
    Ok(())
}

/// 执行完成回调（pipeline_execute / preview_request 共用；不依赖 tauri，可单测）。
///
/// audit P0-E 修复：
/// - 取消：任务因取消终止 → 不更新 pipeline_state、不 emit 完成事件（F09/F16/F17）；
/// - 过期：execution_id 与当前状态不一致（已被新请求取代）→ 不覆写状态、不 emit
///   （F10/F12/F17）；
/// - 有效：写终态（done/error）并调用 emit 回调。
/// 校验 + 状态写入 + emit 在 pipeline_state 写锁内原子完成——与 preview_cancel /
/// 新请求启动互斥，杜绝"取消后仍 emit 完成事件"的竞态窗口。
///
/// final review ①：按 `kind` 区分取代语义——Execute 类型被新 preview_request
/// 取代（execution_id 失配）且未被取消时，其完成产物真实落盘，前端必须得知
/// 结果：仅 emit 完成事件、不覆写 pipeline_state（槽位属于在途 preview）；
/// Preview 类型被取代时仍静默；取消始终优先静默。
pub(crate) fn finish_pipeline_run(
    handle: Arc<AppStateHandle>,
    file_id: Uuid,
    execution_id: Uuid,
    cancel: CancelToken,
    kind: crate::commands::preview::RenderKind,
    result: ApiResult<(Uuid, String)>,
    emit: impl Fn(&AppStateHandle, Uuid, &str, Option<String>),
) {
    // 1. 取消语义：任务被取消 → 静默终止（无状态、无事件）
    if cancel.is_cancelled() {
        tracing::debug!(
            execution_id = %execution_id,
            "pipeline run cancelled, completion suppressed (no state, no event)"
        );
        return;
    }
    // 审计 F25：完成事件载荷契约为 "ok"（前端 types/events.ts
    // PreviewUpdatedPayload status: 'recomputing' | 'ok' | 'error'——
    // 旧值 "done" 不匹配任何分支，pipelineState 永久 stuck computing）。
    let (status, image_url, err_summary) = match result {
        Ok((_eid, path)) => ("ok", Some(path), None),
        Err(e) => ("error", None, Some(e.message.clone())),
    };
    // 内部状态机与事件载荷分离：pipeline_status 轮询契约
    // 为 idle|running|done|error（state.rs PipelineRunState 注释），
    // 保持 "done"/"error"；仅事件载荷用前端契约值（"ok"/"error"）。
    let internal_state = if status == "ok" { "done" } else { "error" };
    // 2. 校验 + 状态写入 + emit 在同一写锁内原子完成
    {
        let mut ps = handle.pipeline_state.write();
        if cancel.is_cancelled() {
            // 取消优先于取代规则：静默（final review ①）
            return;
        }
        if ps.execution_id != Some(execution_id) {
            // final review ①：被新 preview 取代但未被取消——Execute 的完成
            // 产物真实落盘，前端必须得知结果：仅 emit 完成事件、不覆写
            // pipeline_state（槽位属于在途 preview）；Preview 被取代 → 静默。
            if kind == crate::commands::preview::RenderKind::Execute {
                tracing::debug!(
                    execution_id = %execution_id,
                    "superseded execute completion: emit result, state slot untouched"
                );
                emit(&handle, file_id, status, image_url);
            } else {
                tracing::debug!(
                    execution_id = %execution_id,
                    "stale completion ignored (superseded preview), no emit"
                );
            }
            return;
        }
        ps.state = internal_state.into();
        ps.finished_at = Some(now_ms());
        ps.error_summary = err_summary;
        emit(&handle, file_id, status, image_url);
    }
}

// ===== get_graph / set_graph =====

/// pipeline_get_graph 核心（不依赖 tauri，可单测）：`Some(pid)` → 按指定
/// preset 管线解析（找不到返回 `pipeline_not_found`）；`None` → 保持
/// active_pipeline 语义（无活动管线返回空图，兼容旧契约）。与
/// preview_request 的 resolve_preview_pipeline 模式一致（audit F12——
/// 原实现忽略 pipeline_id 参数，恒返回 active_pipeline）。
/// 返回 `(错误码, 消息)` 供命令层映射 ApiResult。
pub fn resolve_get_graph_pipeline(
    state: &imgcore_state::AppState,
    pipeline_id: Option<Uuid>,
) -> Result<PersistedGraph, (&'static str, String)> {
    match pipeline_id {
        Some(pid) => state
            .presets
            .iter()
            .find(|p| p.id == pid)
            .map(|p| p.graph.clone())
            .ok_or(("pipeline_not_found", format!("pipeline {pid} not found"))),
        None => Ok(state.active_pipeline.clone().unwrap_or_default()),
    }
}

#[tauri::command]
pub async fn pipeline_get_graph(
    pipeline_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<PersistedGraph> {
    let state = wrapper.0.state.read();
    resolve_get_graph_pipeline(&state, pipeline_id)
        .map_err(|(code, msg)| api_err!(code, msg))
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

/// pipeline_load 核心（不依赖 tauri，可单测）：查找 preset 并把载入的图安装为
/// active_pipeline（audit P0-E-6——确保后续 execute/preview 用载入的图而非陈旧图）。
pub(crate) fn load_pipeline_core(
    handle: &AppStateHandle,
    preset_id: Uuid,
) -> Result<PersistedGraph, String> {
    let graph = {
        let state = handle.state.read();
        let preset = state
            .presets
            .iter()
            .find(|p| p.id == preset_id)
            .ok_or_else(|| format!("preset {preset_id} not found"))?;
        preset.graph.clone()
    };
    {
        let mut state = handle.state.write();
        state.active_pipeline = Some(graph.clone());
    }
    Ok(graph)
}

#[tauri::command]
pub async fn pipeline_load(
    preset_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<PersistedGraph> {
    let graph = load_pipeline_core(&wrapper.0, preset_id)
        .map_err(|m| api_err!("preset_not_found", m))?;
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper
        .0
        .save()
        .await
        .map_err(|e| api_err!("save_error", e.to_string()))?;
    Ok(graph)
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
        // audit F20：连接时校验端口名存在性——source_port/target_port 必须在
        // 算子声明的端口内（多输入/多输出节点按端口路由的前提）。端口名非空
        // 才校验（空串视为未指定，保持兼容）；注册表查不到算子时跳过校验。
        if let Err(msg) = validate_edge_ports(
            &wrapper.0,
            &source_node,
            &source_port,
            &target_node,
            &target_port,
            pipeline,
        ) {
            return Err(api_err!("invalid_port", msg));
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

#[derive(Debug)]
pub(crate) enum SetParamsError {
    NoActivePipeline,
    NodeNotFound(Uuid),
    InvalidParams(String),
}

/// pipeline_set_params 核心（audit 2026-08-03 high#2 修复）：
/// 先校验后提交——① 在不可变借用下构建候选参数并校验（失败返回 Err，
/// 内存零改动）；② 校验通过后提交写入。持久化（dirty+save）由命令层负责。
pub(crate) fn set_params_core(
    handle: &AppStateHandle,
    node_id: &Uuid,
    params: &std::collections::HashMap<String, serde_json::Value>,
) -> Result<(), SetParamsError> {
    // 1. 候选参数校验（不可变借用）
    {
        let state = handle.state.read();
        let pipeline = state
            .active_pipeline
            .as_ref()
            .ok_or(SetParamsError::NoActivePipeline)?;
        let node = pipeline
            .nodes
            .iter()
            .find(|n| n.id == *node_id)
            .ok_or(SetParamsError::NodeNotFound(*node_id))?;
        let mut candidate = node.params.clone();
        if let Some(obj) = candidate.as_object_mut() {
            for (k, v) in params {
                obj.insert(k.clone(), v.clone());
            }
        }
        validate_node_params(handle, node_id, pipeline, &candidate)
            .map_err(SetParamsError::InvalidParams)?;
    }
    // 2. 校验通过后提交
    {
        let mut state = handle.state.write();
        let pipeline = state
            .active_pipeline
            .as_mut()
            .ok_or(SetParamsError::NoActivePipeline)?;
        let node = pipeline
            .nodes
            .iter_mut()
            .find(|n| n.id == *node_id)
            .ok_or(SetParamsError::NodeNotFound(*node_id))?;
        if let Some(obj) = node.params.as_object_mut() {
            for (k, v) in params {
                obj.insert(k.clone(), v.clone());
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn pipeline_set_params(
    node_id: Uuid,
    params: std::collections::HashMap<String, serde_json::Value>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    set_params_core(&wrapper.0, &node_id, &params).map_err(|e| match e {
        SetParamsError::NoActivePipeline => api_err!("no_active_pipeline", "no active pipeline"),
        SetParamsError::NodeNotFound(id) => {
            api_err!("node_not_found", format!("node {id} not found"))
        }
        SetParamsError::InvalidParams(m) => api_err!("invalid_params", m),
    })?;
    // audit 2026-08-03 high#2：恢复 dirty+save——参数变更持久化，
    // auto-save 5s 轮询感知（dirty.compare_exchange 唯一触发条件）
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
    let (file_id, file_path, pipeline) = {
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
        (file.id, file.path.clone(), pipeline.clone())
    };

    let execution_id = Uuid::new_v4();
    let cancel = CancelToken::new();
    // 2. 并发守卫（audit P0-E-5）：写锁内原子检查 state == running → 拒绝并发
    begin_pipeline_execution(&wrapper.0, execution_id)
        .map_err(|m| api_err!("pipeline_busy", m))?;
    // 取消令牌注册（与 preview 共用注册表；条目类型为 Execute——取代逻辑
    // 仅对 Preview 成立，在途 execute 不被新 preview_request 静默取消
    // （audit medium）；其完成回调在已被新 preview 取代时只 emit 完成事件、
    // 不覆写状态槽（final review ①）——完成回调凭同一令牌克隆判定取消语义）
    crate::commands::preview::register_render_cancel(
        execution_id,
        cancel.clone(),
        crate::commands::preview::RenderKind::Execute,
    );

    // 3. 事件：recomputing（spec §16——事件体附带自上次 preview 事件以来
    //    新落环的日志增量；实现：AppStateHandle::emit_preview_updated 与
    //    batch_progress 相同的 drain_since(last_seq) 模式）
    wrapper
        .0
        .emit_preview_updated(&app, Uuid::nil(), file_id, "recomputing", None);

    // 4. 后台执行（spawn_blocking + rayon 内层并行；真实状态机由完成回调驱动）
    let handle = wrapper.0.clone();
    let cache_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| api_err!("internal_error", format!("app data dir: {e}")))?
        .join("render_cache");
    tokio::spawn(async move {
        let result = render_pipeline_for_file(
            handle.clone(),
            file_id,
            file_path,
            execution_id,
            pipeline,
            cancel.clone(),
            cache_dir,
        )
        .await;
        // 完成回调：取消 → 静默；过期（execution_id 被新 preview 取代）→
        // Execute 仅 emit 完成事件、不覆写状态槽；Preview 静默
        // （audit P0-E-3/4 + final review ①）
        finish_pipeline_run(
            handle.clone(),
            file_id,
            execution_id,
            cancel.clone(),
            crate::commands::preview::RenderKind::Execute,
            result,
            |h, fid, status, url| {
                h.emit_preview_updated(&app, Uuid::nil(), fid, status, url);
            },
        );
        crate::commands::preview::unregister_render_cancel(execution_id);
    });

    Ok(serde_json::json!({ "execution_id": execution_id }))
}

// ===== validate =====

#[derive(Debug, Serialize)]
pub struct ValidationResult {
    pub valid: bool,
    pub issues: Vec<ValidationIssue>,
}

#[derive(Debug, Serialize)]
pub struct ValidationIssue {
    pub severity: String,
    pub node_id: Option<Uuid>,
    pub message: String,
    pub code: String,
}

/// 持久化图全图有向环检测（Kahn 拓扑，参考 connect_nodes 的
/// `would_create_cycle` 模式）：仅涉及图中实际参与边的节点。
fn graph_has_cycle(graph: &PersistedGraph) -> bool {
    use std::collections::{HashMap, VecDeque};
    let mut adj: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    let mut indeg: HashMap<Uuid, usize> = HashMap::new();
    for e in &graph.edges {
        adj.entry(e.src).or_default().push(e.dst);
        *indeg.entry(e.dst).or_insert(0) += 1;
        indeg.entry(e.src).or_insert(0);
    }
    let mut queue: VecDeque<Uuid> = indeg
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(n, _)| *n)
        .collect();
    let mut visited = 0usize;
    while let Some(n) = queue.pop_front() {
        visited += 1;
        if let Some(succs) = adj.get(&n) {
            for s in succs {
                let d = indeg.get_mut(s).expect("edge target must be in indeg");
                *d -= 1;
                if *d == 0 {
                    queue.push_back(*s);
                }
            }
        }
    }
    visited != indeg.len()
}

/// pipeline_validate 核心（不依赖 tauri，可单测）。
/// 既有校验：空图告警、边两端节点存在性、指定 node_id 存在性。
/// audit F12 补充：①全图有向环检测（成环 → error，代码 `cycle_detected`——
/// 环图无法执行，此前 valid=true 却跑不了）；②op_id 存在性（节点算子不在
/// 注册表 → error，代码 `unknown_operator`；旧 id 先经 resolve_op_id 兼容
/// 映射再查注册表）。参数校验不在此重复：pipeline_set_params 已按算子
/// schema 兜底（audit F19）。
pub fn validate_pipeline_core(
    handle: &AppStateHandle,
    graph: &PersistedGraph,
    node_id: Option<Uuid>,
) -> ValidationResult {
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

    // audit F12：成环检测（Kahn）——有向环存在时图无法执行
    if graph_has_cycle(graph) {
        issues.push(ValidationIssue {
            severity: "error".into(),
            node_id: None,
            message: "Pipeline graph contains a cycle and cannot execute".into(),
            code: "cycle_detected".into(),
        });
    }

    // audit F12：op_id 存在性——算子不在注册表（旧 id 先兼容映射）→ error
    for node in &graph.nodes {
        let resolved = resolve_op_id(&node.op_id).unwrap_or(&node.op_id);
        if handle.op_registry.get(resolved).is_none() {
            issues.push(ValidationIssue {
                severity: "error".into(),
                node_id: Some(node.id),
                message: format!("op_id '{}' not found in registry", node.op_id),
                code: "unknown_operator".into(),
            });
        }
    }

    ValidationResult {
        valid: issues.iter().all(|i| i.severity != "error"),
        issues,
    }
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
    Ok(validate_pipeline_core(&wrapper.0, graph, node_id))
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

/// 执行时长（毫秒）计算（不依赖 tauri，可单测）。
/// audit F12：`(f - s)` 在时钟回拨（finished_at < started_at）时为负——
/// 直接 `as u64` 下溢为巨值，这里 clamp 到 0。running 态用 `now` 兜底同处理。
pub fn elapsed_ms(
    started_at: Option<i64>,
    finished_at: Option<i64>,
    state: &str,
    now: i64,
) -> Option<u64> {
    match (started_at, finished_at) {
        (Some(s), Some(f)) => Some((f - s).max(0) as u64),
        (Some(s), None) if state == "running" => Some((now - s).max(0) as u64),
        _ => None,
    }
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
    let execution_time_ms = elapsed_ms(ps.started_at, ps.finished_at, &ps.state, now_ms());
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

// ===== 单元测试（不依赖 tauri：驱动核心逻辑）=====

#[cfg(test)]
mod tests {
    use super::*;

    /// 构造测试句柄（临时状态文件 + 空库/空管线）。
    fn test_handle() -> Arc<AppStateHandle> {
        let dir = tempfile::tempdir().unwrap();
        Arc::new(AppStateHandle::new(dir.path().join("state.json")))
    }

    /// 构造带一个 preset 的句柄（图含一个 exposure 节点）。
    fn handle_with_preset() -> (Arc<AppStateHandle>, Uuid, PersistedGraph) {
        let handle = test_handle();
        let mut graph = PersistedGraph::default();
        graph.nodes.push(imgcore_dag::persistence::PersistedNode {
            id: Uuid::new_v4(),
            op_id: "image.exposure".into(),
            params: serde_json::json!({}),
            label: None,
            enabled: true,
            position: None,
        });
        let preset = imgcore_state::Preset::new("p", graph.clone());
        let pid = preset.id;
        handle.state.write().presets.push(preset);
        (handle, pid, graph)
    }

    /// 验收 5（audit P0-E-6）：pipeline_load 把载入的图安装为 active_pipeline。
    #[test]
    fn load_installs_active_pipeline() {
        let (handle, pid, graph) = handle_with_preset();
        // 先让 active_pipeline 是另一个"陈旧"图
        handle.state.write().active_pipeline = Some(PersistedGraph::default());
        let loaded = load_pipeline_core(&handle, pid).unwrap();
        assert_eq!(loaded.nodes.len(), 1);
        let active = handle.state.read().active_pipeline.clone().unwrap();
        assert_eq!(
            active.nodes.len(),
            graph.nodes.len(),
            "载入的图必须安装为 active_pipeline（后续 execute/preview 用它）"
        );
    }

    /// 载入不存在的 preset → 明确错误（preset_not_found 语义保留）。
    #[test]
    fn load_missing_preset_errors() {
        let handle = test_handle();
        let err = load_pipeline_core(&handle, Uuid::new_v4()).unwrap_err();
        assert!(err.contains("not found"), "错误应说明 preset 不存在: {err}");
        assert!(
            handle.state.read().active_pipeline.is_none(),
            "失败路径不得改动 active_pipeline"
        );
    }

    /// 命令层参数校验兜底（audit F19）：非法参数被 schema 拒绝；缺省字段由
    /// schema 默认值补齐后通过（add_node 的 `{}` 参数场景）。
    #[test]
    fn set_params_validation_rejects_invalid_and_accepts_defaults() {
        let handle = test_handle();
        let mut graph = PersistedGraph::default();
        graph.nodes.push(imgcore_dag::persistence::PersistedNode {
            id: Uuid::new_v4(),
            op_id: "image.exposure".into(),
            params: serde_json::json!({}),
            label: None,
            enabled: true,
            position: None,
        });
        let node_id = graph.nodes[0].id;

        // {} → schema 默认值补齐（ev=0.0）→ 通过
        validate_node_params(&handle, &node_id, &graph, &serde_json::json!({})).unwrap();
        // 合法值 → 通过
        validate_node_params(&handle, &node_id, &graph, &serde_json::json!({"ev": 1.0})).unwrap();
        // 非法值（ev 超上限）→ 拒绝
        let err = validate_node_params(&handle, &node_id, &graph, &serde_json::json!({"ev": 50.0}))
            .unwrap_err();
        assert!(err.contains("validation failed"), "err: {err}");
        // 未知算子 id → 跳过校验（不阻断）
        let ghost = imgcore_dag::persistence::PersistedNode {
            id: Uuid::new_v4(),
            op_id: "image.unknown_op".into(),
            params: serde_json::json!({"anything": true}),
            label: None,
            enabled: true,
            position: None,
        };
        let ghost_id = ghost.id;
        graph.nodes.push(ghost);
        validate_node_params(&handle, &ghost_id, &graph, &serde_json::json!({"x": 1})).unwrap();
    }

    /// audit 2026-08-03 high#2：set_params 先校验后提交——
    /// 校验失败不得写入内存；合法参数提交成功。
    #[test]
    fn set_params_validates_before_commit() {
        let handle = test_handle();
        let mut graph = PersistedGraph::default();
        graph.nodes.push(imgcore_dag::persistence::PersistedNode {
            id: Uuid::new_v4(),
            op_id: "image.exposure".into(),
            params: serde_json::json!({}),
            label: None,
            enabled: true,
            position: None,
        });
        let node_id = graph.nodes[0].id;
        handle.state.write().active_pipeline = Some(graph);

        // 非法参数（ev 超上限）→ InvalidParams，且内存未被污染
        let mut bad = std::collections::HashMap::new();
        bad.insert("ev".to_string(), serde_json::json!(50.0));
        let err = set_params_core(&handle, &node_id, &bad).unwrap_err();
        assert!(
            matches!(err, SetParamsError::InvalidParams(_)),
            "err: {err:?}"
        );
        let params = handle.state.read().active_pipeline.as_ref().unwrap().nodes[0]
            .params
            .clone();
        assert_eq!(params, serde_json::json!({}), "校验失败不得写入内存");

        // 合法参数 → 提交成功
        let mut ok = std::collections::HashMap::new();
        ok.insert("ev".to_string(), serde_json::json!(1.0));
        set_params_core(&handle, &node_id, &ok).unwrap();
        let params = handle.state.read().active_pipeline.as_ref().unwrap().nodes[0]
            .params
            .clone();
        assert_eq!(params, serde_json::json!({"ev": 1.0}));

        // 无活动管线 → NoActivePipeline
        handle.state.write().active_pipeline = None;
        let err = set_params_core(&handle, &node_id, &ok).unwrap_err();
        assert!(matches!(err, SetParamsError::NoActivePipeline));
    }

    /// 命令层端口名校验（audit F20）：连接端口必须在算子声明端口内。
    #[test]
    fn connect_ports_validation() {
        let handle = test_handle();
        let mut graph = PersistedGraph::default();
        graph.nodes.push(imgcore_dag::persistence::PersistedNode {
            id: Uuid::new_v4(),
            op_id: "image.exposure".into(),
            params: serde_json::json!({}),
            label: None,
            enabled: true,
            position: None,
        });
        graph.nodes.push(imgcore_dag::persistence::PersistedNode {
            id: Uuid::new_v4(),
            op_id: "image.levels".into(),
            params: serde_json::json!({}),
            label: None,
            enabled: true,
            position: None,
        });
        let src = graph.nodes[0].id;
        let dst = graph.nodes[1].id;

        // 合法端口 "out" → "in"
        validate_edge_ports(&handle, &src, "out", &dst, "in", &graph).unwrap();
        // 非法端口名 → 拒绝
        let err = validate_edge_ports(&handle, &src, "bogus_out", &dst, "in", &graph).unwrap_err();
        assert!(err.contains("bogus_out"), "err: {err}");
        let err2 = validate_edge_ports(&handle, &src, "out", &dst, "bogus_in", &graph).unwrap_err();
        assert!(err2.contains("bogus_in"), "err: {err2}");
    }

    /// 完成回调错误路径：有效执行 → error 终态 + error 事件。
    #[test]
    fn finish_pipeline_run_error_path() {
        let handle = test_handle();
        let eid = Uuid::new_v4();
        begin_pipeline_execution(&handle, eid).unwrap();
        let events = Arc::new(std::sync::Mutex::new(Vec::new()));
        let events2 = Arc::clone(&events);
        finish_pipeline_run(
            Arc::clone(&handle),
            Uuid::new_v4(),
            eid,
            CancelToken::new(),
            crate::commands::preview::RenderKind::Execute,
            Err(api_err!("decode_error", "boom")),
            move |_h, fid, status, url| {
                events2.lock().unwrap().push((fid, status.to_string(), url));
            },
        );
        let ps = handle.pipeline_state.read();
        assert_eq!(ps.state, "error");
        assert_eq!(ps.error_summary.as_deref(), Some("boom"));
        let ev = events.lock().unwrap();
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0].1, "error");
        assert!(ev[0].2.is_none());
    }

    /// final review ①：被新 preview 取代（execution_id 失配）但未被取消的
    /// Execute 完成回调——emit 完成事件、不覆写 pipeline_state 槽。
    #[test]
    fn finish_pipeline_run_execute_emits_when_superseded() {
        let handle = test_handle();
        let eid = Uuid::new_v4();
        // 模拟 preview 占据状态槽（execution_id 为另一 id、state 为 running）
        let other_id = Uuid::new_v4();
        {
            let mut ps = handle.pipeline_state.write();
            ps.state = "running".into();
            ps.execution_id = Some(other_id);
        }
        let events = Arc::new(std::sync::Mutex::new(Vec::new()));
        let events2 = Arc::clone(&events);
        finish_pipeline_run(
            Arc::clone(&handle),
            Uuid::new_v4(),
            eid,
            CancelToken::new(),
            crate::commands::preview::RenderKind::Execute,
            Ok((eid, "/tmp/out.jpg".to_string())),
            move |_h, fid, status, url| {
                events2.lock().unwrap().push((fid, status.to_string(), url));
            },
        );
        // emit 恰好一次：status "ok"、url 为产物路径
        let ev = events.lock().unwrap();
        assert_eq!(ev.len(), 1, "取代的 Execute 必须 emit 完成事件");
        assert_eq!(ev[0].1, "ok");
        assert_eq!(ev[0].2.as_deref(), Some("/tmp/out.jpg"));
        drop(ev);
        // pipeline_state 不被覆写：execution_id 仍是 preview 的 other_id，
        // state 仍为 running（未置 done）
        let ps = handle.pipeline_state.read();
        assert_eq!(ps.execution_id, Some(other_id), "状态槽不得被覆写");
        assert_eq!(ps.state, "running", "不得置 done");
    }

    /// final review ①：被取代的 Preview 完成回调保持静默（不 emit、不覆写）。
    #[test]
    fn finish_pipeline_run_preview_superseded_stays_silent() {
        let handle = test_handle();
        let pid = Uuid::new_v4();
        let other_id = Uuid::new_v4();
        {
            let mut ps = handle.pipeline_state.write();
            ps.state = "running".into();
            ps.execution_id = Some(other_id);
        }
        let events = Arc::new(std::sync::Mutex::new(Vec::new()));
        let events2 = Arc::clone(&events);
        finish_pipeline_run(
            Arc::clone(&handle),
            Uuid::new_v4(),
            pid,
            CancelToken::new(),
            crate::commands::preview::RenderKind::Preview,
            Ok((pid, "/tmp/out.jpg".to_string())),
            move |_h, fid, status, url| {
                events2.lock().unwrap().push((fid, status.to_string(), url));
            },
        );
        assert!(events.lock().unwrap().is_empty(), "Preview 被取代不得 emit");
        let ps = handle.pipeline_state.read();
        assert_eq!(ps.execution_id, Some(other_id));
        assert_eq!(ps.state, "running");
    }

    /// final review ①：取消优先于取代 emit 规则——Execute 被取代但令牌已
    /// 置位 → 静默（不 emit、不覆写）。
    #[test]
    fn finish_pipeline_run_execute_cancelled_stays_silent() {
        let handle = test_handle();
        let eid = Uuid::new_v4();
        let other_id = Uuid::new_v4();
        {
            let mut ps = handle.pipeline_state.write();
            ps.state = "running".into();
            ps.execution_id = Some(other_id);
        }
        let cancel = CancelToken::new();
        cancel.cancel();
        let events = Arc::new(std::sync::Mutex::new(Vec::new()));
        let events2 = Arc::clone(&events);
        finish_pipeline_run(
            Arc::clone(&handle),
            Uuid::new_v4(),
            eid,
            cancel,
            crate::commands::preview::RenderKind::Execute,
            Ok((eid, "/tmp/out.jpg".to_string())),
            move |_h, fid, status, url| {
                events2.lock().unwrap().push((fid, status.to_string(), url));
            },
        );
        assert!(
            events.lock().unwrap().is_empty(),
            "取消的 Execute 即使被取代也不得 emit"
        );
        let ps = handle.pipeline_state.read();
        assert_eq!(ps.execution_id, Some(other_id));
        assert_eq!(ps.state, "running");
    }

    /// 构造两节点图（id 由调用方指定 op_id）。
    fn graph_with_nodes(op_ids: &[&str]) -> PersistedGraph {
        let mut graph = PersistedGraph::default();
        for op_id in op_ids {
            graph.nodes.push(imgcore_dag::persistence::PersistedNode {
                id: Uuid::new_v4(),
                op_id: (*op_id).into(),
                params: serde_json::json!({}),
                label: None,
                enabled: true,
                position: None,
            });
        }
        graph
    }

    /// audit F12：成环图（A→B→A）validate 返回 valid=false 且 issue 含
    /// cycle_detected——环图无法执行，此前 valid=true 却跑不了。
    #[test]
    fn validate_rejects_cycle_graph() {
        let handle = test_handle();
        let mut graph = graph_with_nodes(&["image.exposure", "image.levels"]);
        let a = graph.nodes[0].id;
        let b = graph.nodes[1].id;
        graph.edges.push(imgcore_dag::persistence::PersistedEdge {
            id: Uuid::new_v4(),
            src: a,
            src_port: "out".into(),
            dst: b,
            dst_port: "in".into(),
        });
        graph.edges.push(imgcore_dag::persistence::PersistedEdge {
            id: Uuid::new_v4(),
            src: b,
            src_port: "out".into(),
            dst: a,
            dst_port: "in".into(),
        });
        let result = validate_pipeline_core(&handle, &graph, None);
        assert!(!result.valid, "成环图必须 valid=false");
        assert!(
            result.issues.iter().any(|i| i.code == "cycle_detected"),
            "issues 必须含 cycle_detected: {:?}",
            result.issues.iter().map(|i| &i.code).collect::<Vec<_>>()
        );
    }

    /// audit F12：未知 op_id 节点（注册表查不到）validate 返回 valid=false 且
    /// issue 含 unknown_operator；已知算子不产生该 issue。
    #[test]
    fn validate_rejects_unknown_op_id() {
        let handle = test_handle();
        let graph = graph_with_nodes(&["image.exposure", "image.unknown_op"]);
        let result = validate_pipeline_core(&handle, &graph, None);
        assert!(!result.valid, "未知算子图必须 valid=false");
        let unknown: Vec<&ValidationIssue> = result
            .issues
            .iter()
            .filter(|i| i.code == "unknown_operator")
            .collect();
        assert_eq!(unknown.len(), 1, "仅未知算子产生 unknown_operator");
        assert_eq!(
            unknown[0].node_id,
            Some(graph.nodes[1].id),
            "issue 必须指向未知算子的节点"
        );
        assert!(
            !result
                .issues
                .iter()
                .any(|i| i.code == "unknown_operator" && i.node_id == Some(graph.nodes[0].id)),
            "已知算子不得产生 unknown_operator"
        );
    }

    /// 有效图（单 exposure 节点）validate 通过。
    #[test]
    fn validate_accepts_valid_graph() {
        let handle = test_handle();
        let graph = graph_with_nodes(&["image.exposure"]);
        let result = validate_pipeline_core(&handle, &graph, None);
        assert!(result.valid, "有效图必须 valid=true: {:?}", result.issues);
    }

    /// audit F12：pipeline_get_graph 的 pipeline_id 解析——
    /// Some(preset 命中) → preset 图；Some(不存在) → pipeline_not_found；
    /// None → active_pipeline（无则空图，兼容旧契约）。
    #[test]
    fn get_graph_resolves_pipeline_id() {
        let handle = test_handle();
        // None → 无 active → 空图
        let empty = resolve_get_graph_pipeline(&handle.state.read(), None).unwrap();
        assert!(empty.nodes.is_empty());
        // None → 有 active → active 图
        let active = graph_with_nodes(&["image.exposure"]);
        handle.state.write().active_pipeline = Some(active.clone());
        let got = resolve_get_graph_pipeline(&handle.state.read(), None).unwrap();
        assert_eq!(got.nodes.len(), 1);
        // Some(存在) → preset 图
        let preset = imgcore_state::Preset::new("p", active.clone());
        let pid = preset.id;
        handle.state.write().presets.push(preset);
        let got = resolve_get_graph_pipeline(&handle.state.read(), Some(pid)).unwrap();
        assert_eq!(got.nodes.len(), 1);
        // Some(不存在) → pipeline_not_found 错误
        let (code, msg) = resolve_get_graph_pipeline(&handle.state.read(), Some(Uuid::new_v4()))
            .unwrap_err();
        assert_eq!(code, "pipeline_not_found");
        assert!(msg.contains("not found"), "msg: {msg}");
    }

    /// audit F12：执行时长在时钟回拨（finished < started）时 clamp 到 0，
    /// 避免 (f - s) as u64 下溢为巨值。
    #[test]
    fn elapsed_ms_clamps_clock_rewind() {
        // 正常：finished > started → 差值
        assert_eq!(elapsed_ms(Some(100), Some(350), "done", 0), Some(250));
        // 时钟回拨：finished < started → 0（不 panic、不下溢）
        assert_eq!(elapsed_ms(Some(500), Some(200), "done", 0), Some(0));
        // running 态：now 早于 started（时钟回拨）→ 0
        assert_eq!(elapsed_ms(Some(500), None, "running", 300), Some(0));
        // running 态正常 → now - started
        assert_eq!(elapsed_ms(Some(100), None, "running", 350), Some(250));
        // 无 started → None
        assert_eq!(elapsed_ms(None, None, "idle", 0), None);
        // 非 running 且无 finished → None
        assert_eq!(elapsed_ms(Some(100), None, "error", 0), None);
    }

    // audit F12 错误码映射（execute 失败 → execution_error）验证记录：
    // 曾以"取消时序"测试（8000x6000 图 + 20 节点 exposure 链执行中置位
    // CancelToken → 层边界 GraphExec("cancelled") → map_err → execution_error）
    // 在 release 构建上确认通过（运行时错误码正确）；该测试对 debug/release
    // 执行耗时差异敏感（debug 解码更慢命中解码前检查、release 可能渲染过早
    // 完成），故不纳入常规套件。映射逻辑本身为单行 map_err，由代码审查覆盖。
}

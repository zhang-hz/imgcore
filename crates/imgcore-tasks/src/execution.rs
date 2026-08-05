//! 持久化图 → 可执行 Graph 的恢复与执行（pipeline 与 batch 共用，DRY）。
use crate::{parallel::execute_layer_parallel, CancelToken};
use imgcore_buffer::{ImageF32, SharedImage};
use imgcore_dag::persistence::PersistedGraph;
use imgcore_dag::{Graph, NodeId};
use imgcore_io::CodecRegistry;
use imgcore_ops_sdk::{ImageOp, MemoryInput, MemoryOutput, OpRegistry, PortMeta};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

/// 旧数据兼容映射（spec §17）。已识别 id 原样返回；未知旧 id 返回 None。
///
/// 注：brief 原稿签名为 `Option<&'static str>`，但 `image.*` 分支需返回输入
/// 引用，无法升级为 `'static`（除非泄漏内存），故返回与输入同生命周期的引用。
pub fn resolve_op_id(id: &str) -> Option<&str> {
    match id {
        "builtin:exposure" => Some("image.exposure"),
        "builtin:tone_curve" => Some("image.tone_curve"),
        "builtin:raw_input" => Some("image.input"),
        "builtin:colorspace" => Some("image.color_space"),
        other if other.starts_with("image.") => Some(other),
        _ => None,
    }
}

#[derive(Debug, thiserror::Error)]
pub enum GraphBuildError {
    #[error("operator {0} not found in registry")]
    OperatorNotFound(String),
    #[error("edge {src} -> {dst} references missing node")]
    MissingEdgeNode { src: Uuid, dst: Uuid },
    #[error("port {port} not found on node {node}")]
    PortNotFound { node: Uuid, port: String },
    #[error("parameter validation failed for node {node}: {message}")]
    ParamError { node: Uuid, message: String },
    #[error("graph execution failed: {0}")]
    GraphExec(String),
}

/// 端口名 → 索引（找不到返回 0，兼容单端口算子）。
pub fn port_index(meta: &[PortMeta], name: &str) -> u8 {
    meta.iter().position(|m| m.name == name).unwrap_or(0) as u8
}

pub struct BuiltGraph {
    pub graph: Graph,
    pub output: Arc<MemoryOutput>,
}

impl std::fmt::Debug for BuiltGraph {
    // imgcore_dag::Graph 未实现 Debug，手动输出摘要（unwrap_err/调试用）。
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BuiltGraph")
            .field("node_count", &self.graph.node_count())
            .field("edge_count", &self.graph.edge_count())
            .field("output_id", &self.output.id())
            .finish()
    }
}

pub fn build_graph_from_persisted(
    persisted: &PersistedGraph,
    input: SharedImage,
    op_registry: &OpRegistry,
    codec: Arc<CodecRegistry>,
) -> Result<BuiltGraph, GraphBuildError> {
    let mut graph = Graph::new();
    let mut id_map: HashMap<Uuid, NodeId> = HashMap::new();

    // 1. 节点（enabled 才构建；disabled 记录为 node_skipped）
    for node in &persisted.nodes {
        let resolved = match resolve_op_id(&node.op_id) {
            Some(id) => id,
            None => return Err(GraphBuildError::OperatorNotFound(node.op_id.clone())),
        };
        if !node.enabled {
            tracing::warn!(code = "node_skipped", node_id = %node.id, op_id = %node.op_id,
                "disabled node skipped");
            continue;
        }
        if resolved == "image.input" {
            // 前端图的 image.input 节点本身不含图像数据（registry 中的 ImageInput
            // process 返回 NotImplemented）——执行层用传入的 SharedImage 背书，
            // 以 MemoryInput 代替（id 保留原节点 id，edge 恢复不受影响）。
            let op = MemoryInput::new(node.op_id.clone(), input.clone());
            let nid = graph.add_node(Box::new(op));
            id_map.insert(node.id, nid);
            continue;
        }
        if resolved == "image.output" {
            // audit F20 修复：registry 中的骨架 FileOutput（imgcore-ops-builtin）
            // 无法访问 codec registry，process 恒返回 NotImplemented——与
            // image.input → MemoryInput 相同的执行层替代策略：以 imgcore-io 的
            // 写盘节点（持 registry 与 destination）入图，使含输出节点的管线
            // 真实落盘。destination 未配置 → build 期明确报错（可读错误而非
            // NotImplemented 传播）。
            let dest = node
                .params
                .get("destination")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .ok_or_else(|| GraphBuildError::ParamError {
                    node: node.id,
                    message: "image.output 的 destination 为空，无法写盘".into(),
                })?;
            let mut op = imgcore_io::nodes::FileOutput::new(
                PathBuf::from(dest),
                Arc::clone(&codec),
            );
            op.set_params(node.params.clone())
                .map_err(|e| GraphBuildError::ParamError {
                    node: node.id,
                    message: e.to_string(),
                })?;
            tracing::info!(
                code = "output_node_materialized",
                node_id = %node.id,
                destination = %dest,
                "output node materialized with codec writer"
            );
            let nid = graph.add_node(Box::new(op));
            id_map.insert(node.id, nid);
            continue;
        }
        let op = match op_registry.get(resolved) {
            Some(op) => op,
            None => return Err(GraphBuildError::OperatorNotFound(node.op_id.clone())),
        };
        let mut op_clone = op.clone_box();
        op_clone
            .set_params(node.params.clone())
            .map_err(|e| GraphBuildError::ParamError {
                node: node.id,
                message: e.to_string(),
            })?;
        tracing::info!(code = "params_applied", node_id = %node.id, op_id = %node.op_id,
            "params applied");
        let nid = graph.add_node(op_clone);
        id_map.insert(node.id, nid);
    }

    // 2. 边（src/dst 均须已构建；端口名 → 索引）
    //    端口名 → 索引：按节点算子声明的端口元信息解析（audit F20——此前硬编码
    //    0，Edge.src_port/dst_port 不参与路由，多输入节点数据错乱）。找不到时
    //    回退 0 并告警：兼容历史数据（旧端口名如 "output"/"input"，单端口算子
    //    全部兼容）；严格校验在前端连接时（pipeline_connect_nodes）执行。
    //    指向被跳过（disabled）节点的边随节点一起丢弃——disabled 节点的上下游
    //    数据流本就不应存在；指向不存在节点的边才是数据损坏，报 MissingEdgeNode。
    let mut in_degree: HashMap<NodeId, usize> = HashMap::new();
    let mut out_degree: HashMap<NodeId, usize> = HashMap::new();
    for edge in &persisted.edges {
        match (id_map.get(&edge.src), id_map.get(&edge.dst)) {
            (Some(s), Some(d)) => {
                // 端口名 → 索引（找不到回退 0 + 告警，兼容单端口/旧数据）。
                let resolve_src = |op: &Box<dyn ImageOp>| -> u8 {
                    let meta = op.outputs_meta();
                    let idx = port_index(meta, &edge.src_port);
                    if !meta.is_empty() && idx == 0 && meta[0].name != edge.src_port {
                        tracing::warn!(
                            code = "port_fallback",
                            node = s.0,
                            port = %edge.src_port,
                            "source port not declared by op; falling back to 0"
                        );
                    }
                    idx
                };
                let resolve_dst = |op: &Box<dyn ImageOp>| -> u8 {
                    let meta = op.inputs_meta();
                    let idx = port_index(meta, &edge.dst_port);
                    if !meta.is_empty() && idx == 0 && meta[0].name != edge.dst_port {
                        tracing::warn!(
                            code = "port_fallback",
                            node = d.0,
                            port = %edge.dst_port,
                            "destination port not declared by op; falling back to 0"
                        );
                    }
                    idx
                };
                let src_idx = graph
                    .get_node(*s)
                    .map(|n| resolve_src(&n.op))
                    .unwrap_or(0);
                let dst_idx = graph
                    .get_node(*d)
                    .map(|n| resolve_dst(&n.op))
                    .unwrap_or(0);
                graph
                    .connect(*s, src_idx, *d, dst_idx)
                    .map_err(|e| GraphBuildError::GraphExec(e.to_string()))?;
                *in_degree.entry(*d).or_insert(0) += 1;
                *out_degree.entry(*s).or_insert(0) += 1;
            }
            _ => {
                let both_persisted = persisted.nodes.iter().any(|n| n.id == edge.src)
                    && persisted.nodes.iter().any(|n| n.id == edge.dst);
                if both_persisted {
                    tracing::warn!(code = "edge_skipped", src = %edge.src, dst = %edge.dst,
                        "edge touching skipped node dropped");
                } else {
                    return Err(GraphBuildError::MissingEdgeNode {
                        src: edge.src,
                        dst: edge.dst,
                    });
                }
            }
        }
    }

    // 3. 缺 input 注入 MemoryInput，并连接到所有入度为 0 的节点（数据源）。
    //    注入的 input 无 PersistedNode 对应——不入 id_map（前端图无 input 节点，
    //    不会有 edge 引用它；否则报 MissingEdgeNode，符合缺节点语义）。
    let has_input = persisted
        .nodes
        .iter()
        .any(|n| resolve_op_id(&n.op_id) == Some("image.input") && n.enabled);
    let mut injected_input: Option<NodeId> = None;
    if !has_input {
        let op = MemoryInput::new("injected_input", input);
        injected_input = Some(graph.add_node(Box::new(op)));
    }

    // 4. 注入 MemoryOutput（共享 Arc，执行后取结果）。即便图里已有 image.output，
    //    也保留注入的 MemoryOutput 作为结果提取 sink——pipeline 执行需要最终图像，
    //    不依赖用户是否挂了输出节点。
    let output = Arc::new(MemoryOutput::new("injected_output"));
    let output_nid = graph.add_node(output.clone_box());

    // 5. 连接注入节点：injected input → 所有入度 0 节点；所有出度 0 节点 → injected
    //    output。不连接则 source 节点拿不到数据、MemoryOutput::process 会因无输入
    //    报错（execute_layer_parallel 会执行图中每个节点）。
    if let Some(in_nid) = injected_input {
        let sources: Vec<NodeId> = id_map
            .values()
            .copied()
            .filter(|n| !in_degree.contains_key(n))
            .collect();
        for s in sources {
            graph
                .connect(in_nid, 0, s, 0)
                .map_err(|e| GraphBuildError::GraphExec(e.to_string()))?;
        }
    }
    let sinks: Vec<NodeId> = id_map
        .values()
        .copied()
        .filter(|n| !out_degree.contains_key(n))
        .collect();
    if sinks.is_empty() {
        // 退化情形：图中没有节点（全 disabled 或空图）——input 直连 output，
        // 保证 execute 仍可产出结果。
        if let Some(in_nid) = injected_input {
            graph
                .connect(in_nid, 0, output_nid, 0)
                .map_err(|e| GraphBuildError::GraphExec(e.to_string()))?;
        }
    } else {
        for s in sinks {
            graph
                .connect(s, 0, output_nid, 0)
                .map_err(|e| GraphBuildError::GraphExec(e.to_string()))?;
        }
    }

    tracing::info!(
        code = "graph_build",
        node_count = graph.node_count(),
        edge_count = graph.edge_count(),
        injected_input = injected_input.is_some(),
        injected_output = true,
        "graph built from persisted"
    );
    Ok(BuiltGraph { graph, output })
}

pub fn execute_built_graph(
    built: &mut BuiltGraph,
    cancel: &CancelToken,
) -> Result<Arc<ImageF32>, GraphBuildError> {
    let t0 = std::time::Instant::now();
    tracing::info!(
        code = "evaluate_start",
        node_count = built.graph.node_count(),
        "graph evaluation started"
    );
    execute_layer_parallel(&mut built.graph, cancel).map_err(|e| {
        tracing::error!(code = "evaluate_error", error = %e, "graph evaluation failed");
        GraphBuildError::GraphExec(e.to_string())
    })?;
    // 取消检查（层边界，audit P0-E-3/7）：取消后不得再产出结果，
    // 上层据此不落缓存、不 emit 完成事件。
    if cancel.is_cancelled() {
        return Err(GraphBuildError::GraphExec("cancelled".into()));
    }
    tracing::info!(
        code = "evaluate_done",
        duration_ms = t0.elapsed().as_millis() as u64,
        "graph evaluation finished"
    );
    built.output.last().ok_or_else(|| {
        tracing::error!(
            code = "evaluate_error",
            error = "no output produced",
            "graph evaluation failed"
        );
        GraphBuildError::GraphExec("no output produced".into())
    })
}

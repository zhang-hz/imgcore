//! Per-layer parallel DAG execution using rayon.
//!
//! This module provides [`execute_layer_parallel`], which evaluates a [`Graph`]
//! one topological layer at a time, executing all nodes within each layer
//! concurrently via [`rayon::par_iter`].

use imgcore_buffer::SharedImage;
use imgcore_dag::topology::topo_layers;
use imgcore_dag::{Graph, NodeId};
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use rayon::prelude::*;
use std::collections::HashMap;

use crate::CancelToken;

/// Execute a DAG with per-layer parallelism via rayon.
///
/// Nodes are grouped into topological layers such that nodes within a layer
/// have no data dependencies on each other and can therefore be executed
/// concurrently. Layers are visited sequentially; within each layer,
/// [`rayon::par_iter`] is used for parallel execution.
///
/// # Errors
///
/// Returns `OpError::InvalidInput` if the graph contains a cycle or if the
/// operation is cancelled. Propagates any [`OpError`] returned by individual
/// node `process` calls.
pub fn execute_layer_parallel(graph: &mut Graph, cancel: &CancelToken) -> Result<(), OpError> {
    let layers =
        topo_layers(graph).map_err(|_| OpError::InvalidInput("cycle detected in DAG".into()))?;

    // audit F24（性能/资源）：预计算两层元数据——
    // 1) `last_consumer`：每个节点的"最后一个消费者所在层"。某层处理完后，
    //    最后消费者在该层的节点缓存即被消费完毕，可立即释放中间结果（否则
    //    全部节点输出会保留到 built 析构，长管线内存峰值 = 节点数 × 图像大小）；
    // 2) `out_edges`：每个节点的后继边数。唯一消费者（出边 == 1）时输入可取
    //    所有权（零拷贝交接给算子，配合算子内 COW 原地复用）；多消费者只能
    //    克隆 Arc 句柄（各消费者独立）。
    let mut last_consumer: HashMap<NodeId, usize> = HashMap::new();
    let mut out_edges: HashMap<NodeId, usize> = HashMap::new();
    for (li, layer) in layers.iter().enumerate() {
        for node_id in layer {
            for (pred, _) in graph.predecessor_ports(*node_id) {
                last_consumer
                    .entry(pred)
                    .and_modify(|m| *m = (*m).max(li))
                    .or_insert(li);
                *out_edges.entry(pred).or_insert(0) += 1;
            }
        }
    }

    for (li, layer) in layers.iter().enumerate() {
        if cancel.is_cancelled() {
            return Err(OpError::InvalidInput("cancelled".into()));
        }

        // Collect work items from the graph so we can process them in parallel
        // without borrowing `graph` mutably.
        let work: Vec<(NodeId, Box<dyn ImageOp>, Vec<SharedImage>)> = layer
            .iter()
            .filter_map(|node_id| {
                // 先取算子克隆（不可变借用立即结束，后续取所有权需可变借用）。
                let op = graph.get_node(*node_id)?.op.clone_box();
                // 输入按边上的 dst_port 路由（audit F20：多输入节点按端口取
                // 输入，不得按边序拼接——Edge.src_port/dst_port 此前不参与）。
                let mut by_port: Vec<(u8, SharedImage)> = Vec::new();
                for (pred, dst_port) in graph.predecessor_ports(*node_id) {
                    let take_owned = out_edges.get(&pred).copied().unwrap_or(0) == 1;
                    if take_owned {
                        // 唯一消费者：直接取走缓存所有权（零拷贝——算子内 COW
                        // 在唯一所有权时原地复用缓冲区，省掉整幅深拷贝）。
                        if let Some(cached) = graph.get_node_mut(pred).and_then(|d| d.cached.take())
                        {
                            for img in cached {
                                by_port.push((dst_port, img));
                            }
                        }
                    } else if let Some(p_desc) = graph.get_node(pred) {
                        if let Some(ref cached) = p_desc.cached {
                            for img in cached.iter().cloned() {
                                by_port.push((dst_port, img));
                            }
                        }
                    }
                }
                by_port.sort_by_key(|(port, _)| *port);
                let inputs: Vec<SharedImage> =
                    by_port.into_iter().map(|(_, img)| img).collect();
                Some((*node_id, op, inputs))
            })
            .collect();

        // Execute all nodes in this layer in parallel via rayon.
        let results: Result<Vec<(NodeId, Vec<SharedImage>)>, OpError> = work
            .into_par_iter()
            .map(|(node_id, op, inputs)| {
                // 取消令牌贯穿（audit P0-E-7）：注入调用方令牌（而非 OpContext::new
                // 自建的独立令牌），使算子内 ctx.cancel.is_cancelled() 检查生效。
                // 进入算子前先查一次取消——取消后不再执行本层节点。
                let mut ctx = OpContext::new()?;
                ctx.cancel = cancel.clone();
                if ctx.cancel.is_cancelled() {
                    return Err(OpError::InvalidInput("cancelled".into()));
                }
                let outputs = op.process(&mut ctx, &inputs)?;
                Ok((node_id, outputs))
            })
            .collect();

        // Write results back to the graph sequentially.
        for (node_id, outputs) in results? {
            if let Some(desc) = graph.get_node_mut(node_id) {
                desc.cached = Some(outputs);
                desc.dirty = false;
            }
        }

        // audit F24：层间释放中间结果——本层已处理完毕，最后消费者在本层的
        // 节点缓存不再被任何后续层读取，立即释放（长管线峰值内存由"全部节点
        // 输出"降为"当前层 + 下一层"）。无消费者的 sink 节点缓存保留（测试
        // 与调用方可经节点缓存读取输出）。
        for (node_id, last) in &last_consumer {
            if *last == li {
                if let Some(desc) = graph.get_node_mut(*node_id) {
                    desc.cached = None;
                }
            }
        }
    }

    Ok(())
}

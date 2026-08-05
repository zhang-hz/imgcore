use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext};

use crate::cancel::CancelToken;
use crate::errors::{DagError, DagResult};
use crate::graph::{Graph, NodeId};

/// Execute a single image operation with the given inputs.
///
/// Creates a fresh `OpContext` with its own cancel token and delegates to
/// `op.process()`. Use [`execute_node_with_cancel`] when the caller already
/// holds a cancel token (e.g. the scheduler's watchdog) and wants the op
/// to observe it.
pub fn execute_node(
    op: &dyn ImageOp,
    inputs: Vec<SharedImage>,
) -> Result<Vec<SharedImage>, imgcore_ops_sdk::OpError> {
    let mut ctx = OpContext::new()?;
    op.process(&mut ctx, &inputs)
}

/// Like [`execute_node`], but injects the supplied [`CancelToken`] into the
/// `OpContext` so the op can cooperatively abort mid-process.
///
/// This is the path used by the scheduler when a watchdog is configured:
/// the watchdog flips the same token, and well-behaved ops observe it via
/// `ctx.cancel.is_cancelled()`.
pub fn execute_node_with_cancel(
    op: &dyn ImageOp,
    inputs: Vec<SharedImage>,
    cancel: CancelToken,
) -> Result<Vec<SharedImage>, imgcore_ops_sdk::OpError> {
    let mut ctx = OpContext::new()?;
    ctx.cancel = cancel;
    op.process(&mut ctx, &inputs)
}

/// Evaluate the entire graph in topological order.
///
/// Dirty nodes are re-evaluated and their outputs cached. Upstream inputs are
/// collected from predecessor nodes' cached results.
pub fn evaluate_graph(graph: &mut Graph) -> DagResult<()> {
    let ids: Vec<_> = crate::topology::topo_order(graph)?;
    for id in ids {
        let (op, inputs) = {
            let desc = graph
                .nodes
                .get(&id)
                .ok_or(DagError::NodeNotFound { id: id.0 })?;
            if !desc.dirty {
                if let Some(ref _cached) = desc.cached {
                    continue;
                }
            }
            // collect upstream inputs, 按边上的 dst_port 路由（audit F20——
            // 多输入节点不得按边序拼接）。
            let mut by_port: Vec<(u8, SharedImage)> = Vec::new();
            for (pred, dst_port) in graph.predecessor_ports(id) {
                if let Some(p_desc) = graph.nodes.get(&pred) {
                    if let Some(ref cached) = p_desc.cached {
                        for img in cached.iter().cloned() {
                            by_port.push((dst_port, img));
                        }
                    }
                }
            }
            by_port.sort_by_key(|(port, _)| *port);
            let ins: Vec<SharedImage> = by_port.into_iter().map(|(_, img)| img).collect();
            let op_ptr: &dyn ImageOp = &*desc.op;
            (op_ptr, ins)
        };
        let outputs = execute_node(op, inputs)?;
        if let Some(desc) = graph.nodes.get_mut(&id) {
            desc.cached = Some(outputs);
            desc.dirty = false;
        }
    }
    Ok(())
}

impl Graph {
    /// Return the list of immediate predecessor `NodeId`s for a given node.
    pub fn predecessors(&self, id: NodeId) -> Vec<NodeId> {
        let Ok(idx) = self.idx(id) else {
            return Vec::new();
        };
        self.inner
            .neighbors_directed(idx, petgraph::Direction::Incoming)
            .map(|i| self.inner[i])
            .collect()
    }
}

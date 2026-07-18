use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::{ImageOp, OpContext};

use crate::errors::{DagError, DagResult};
use crate::graph::{Graph, NodeId};

/// Execute a single image operation with the given inputs.
///
/// Creates a fresh `OpContext` and delegates to `op.process()`.
pub fn execute_node(
    op: &dyn ImageOp,
    inputs: Vec<SharedImage>,
) -> Result<Vec<SharedImage>, imgcore_ops_sdk::OpError> {
    let mut ctx = OpContext::new()?;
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
            // collect upstream inputs
            let mut ins = Vec::new();
            for pred in graph.predecessors(id) {
                if let Some(p_desc) = graph.nodes.get(&pred) {
                    if let Some(ref cached) = p_desc.cached {
                        ins.extend(cached.iter().cloned());
                    }
                }
            }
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

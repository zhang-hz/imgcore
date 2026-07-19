#![allow(unused_imports, unused_variables, dead_code)]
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

    for layer in &layers {
        if cancel.is_cancelled() {
            return Err(OpError::InvalidInput("cancelled".into()));
        }

        // Collect work items from the graph so we can process them in parallel
        // without borrowing `graph` mutably.
        let work: Vec<(NodeId, Box<dyn ImageOp>, Vec<SharedImage>)> = layer
            .iter()
            .filter_map(|node_id| {
                let desc = graph.get_node(*node_id)?;
                let mut inputs = Vec::new();
                for pred in graph.predecessors(*node_id) {
                    if let Some(p_desc) = graph.get_node(pred) {
                        if let Some(ref cached) = p_desc.cached {
                            inputs.extend(cached.iter().cloned());
                        }
                    }
                }
                Some((*node_id, desc.op.clone_box(), inputs))
            })
            .collect();

        // Execute all nodes in this layer in parallel via rayon.
        let results: Result<Vec<(NodeId, Vec<SharedImage>)>, OpError> = work
            .into_par_iter()
            .map(|(node_id, op, inputs)| {
                let mut ctx = OpContext::new()?;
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
    }

    Ok(())
}

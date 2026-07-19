use petgraph::algo::toposort;
use std::collections::{HashMap, HashSet, VecDeque};

use crate::errors::{DagError, DagResult};
use crate::graph::{Graph, NodeId};

/// Compute a topological ordering of the nodes in `graph`.
///
/// Returns `Err(DagError::Cycle)` if the graph contains a cycle.
pub fn topo_order(graph: &Graph) -> DagResult<Vec<NodeId>> {
    let result = toposort(&graph.inner, None).map_err(|_| DagError::Cycle)?;
    Ok(result.into_iter().map(|i| graph.inner[i]).collect())
}

/// Partition the graph into execution layers.
///
/// Layer 0 contains all nodes with no predecessors (sources). Each subsequent
/// layer `k` contains nodes whose remaining unaccounted predecessors all live
/// in earlier layers. Nodes within a single layer are independent and can be
/// evaluated in parallel.
///
/// Returns `Err(DagError::Cycle)` if the graph contains a cycle.
pub fn topo_layers(graph: &Graph) -> DagResult<Vec<Vec<NodeId>>> {
    // in-degree for each node index, expressed in terms of remaining
    // predecessors (decremented as we assign layers).
    let mut remaining: HashMap<petgraph::graph::NodeIndex, usize> = HashMap::new();
    for idx in graph.inner.node_indices() {
        remaining.insert(
            idx,
            graph
                .inner
                .neighbors_directed(idx, petgraph::Direction::Incoming)
                .count(),
        );
    }

    let mut layers: Vec<Vec<NodeId>> = Vec::new();
    let mut visited: HashSet<petgraph::graph::NodeIndex> = HashSet::new();

    loop {
        // collect nodes whose remaining in-degree is zero and not yet placed.
        let ready: Vec<petgraph::graph::NodeIndex> = remaining
            .iter()
            .filter(|(idx, deg)| **deg == 0 && !visited.contains(*idx))
            .map(|(idx, _)| *idx)
            .collect();

        if ready.is_empty() {
            break;
        }

        let mut layer_ids: Vec<NodeId> = Vec::with_capacity(ready.len());
        for idx in ready {
            visited.insert(idx);
            layer_ids.push(graph.inner[idx]);
            // decrement remaining in-degree of downstream nodes
            for succ in graph
                .inner
                .neighbors_directed(idx, petgraph::Direction::Outgoing)
            {
                if let Some(d) = remaining.get_mut(&succ) {
                    *d = d.saturating_sub(1);
                }
            }
        }
        if !layer_ids.is_empty() {
            layers.push(layer_ids);
        }
    }

    if visited.len() != graph.inner.node_count() {
        return Err(DagError::Cycle);
    }
    Ok(layers)
}

/// Convenience BFS variant of [`topo_layers`] returning the nodes in a flat
/// order grouped by layer (still grouped, as `Vec<Vec<NodeId>>`).
#[allow(dead_code)]
pub fn topo_layers_bfs(graph: &Graph) -> DagResult<Vec<Vec<NodeId>>> {
    topo_layers(graph).map(|layers| {
        let mut flat: Vec<Vec<NodeId>> = Vec::new();
        let mut q: VecDeque<NodeId> = VecDeque::new();
        for layer in layers {
            flat.push(layer.clone());
            for n in layer {
                q.push_back(n);
            }
        }
        // Drain the queue into a single layer to keep callers that expect
        // well-defined output happy; the structure still preserves layering.
        let _ = q;
        flat
    })
}

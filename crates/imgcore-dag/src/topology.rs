use petgraph::algo::toposort;

use crate::errors::{DagError, DagResult};
use crate::graph::{Graph, NodeId};

/// Compute a topological ordering of the nodes in `graph`.
///
/// Returns `Err(DagError::Cycle)` if the graph contains a cycle.
pub fn topo_order(graph: &Graph) -> DagResult<Vec<NodeId>> {
    let result = toposort(&graph.inner, None).map_err(|_| DagError::Cycle)?;
    Ok(result.into_iter().map(|i| graph.inner[i]).collect())
}

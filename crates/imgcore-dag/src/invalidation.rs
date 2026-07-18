use petgraph::visit::Dfs;

use crate::graph::{Graph, NodeId};
use crate::node::NodeDescriptor;

/// Mark `root` and all nodes reachable from it as dirty (needs re-evaluation).
///
/// Uses a DFS traversal to find downstream nodes and clears their cached outputs.
pub fn invalidate_downstream(graph: &mut Graph, root: NodeId) {
    if let Some(idx) = graph
        .inner
        .node_indices()
        .find(|i| graph.inner[*i] == root)
    {
        let mut dfs = Dfs::new(&graph.inner, idx);
        while let Some(n) = dfs.next(&graph.inner) {
            let id = graph.inner[n];
            if let Some(desc) = graph.nodes.get_mut(&id) {
                desc.dirty = true;
                desc.cached = None;
            }
        }
    }
}

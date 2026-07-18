use petgraph::graph::DiGraph;
use petgraph::visit::EdgeRef;
use std::collections::HashMap;

use imgcore_ops_sdk::ImageOp;

use crate::errors::{DagError, DagResult};
use crate::node::NodeDescriptor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Edge {
    pub src_port: u8,
    pub dst_port: u8,
    pub sync_id: Option<u64>,
}

#[derive(Default)]
pub struct Graph {
    pub(crate) inner: DiGraph<NodeId, Edge>,
    pub(crate) nodes: HashMap<NodeId, NodeDescriptor>,
    next_node: u64,
}

impl Graph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, op: Box<dyn ImageOp>) -> NodeId {
        let id = NodeId(self.next_node);
        self.next_node += 1;
        let desc = NodeDescriptor::new(id, op);
        self.nodes.insert(id, desc);
        self.inner.add_node(id);
        id
    }

    pub fn remove_node(&mut self, id: NodeId) {
        self.nodes.remove(&id);
        if let Some(idx) = self
            .inner
            .node_indices()
            .find(|i| self.inner[*i] == id)
        {
            self.inner.remove_node(idx);
        }
    }

    pub fn connect(
        &mut self,
        src: NodeId,
        src_port: u8,
        dst: NodeId,
        dst_port: u8,
    ) -> DagResult<()> {
        if self.has_path(dst, src) {
            return Err(DagError::Cycle);
        }
        self.inner.add_edge(
            self.idx(src),
            self.idx(dst),
            Edge {
                src_port,
                dst_port,
                sync_id: None,
            },
        );
        Ok(())
    }

    pub fn disconnect(&mut self, src: NodeId, dst: NodeId) {
        let edges: Vec<_> = self
            .inner
            .edges_connecting(self.idx(src), self.idx(dst))
            .map(|e| e.id())
            .collect();
        for e in edges {
            self.inner.remove_edge(e);
        }
    }

    pub(crate) fn idx(&self, id: NodeId) -> petgraph::graph::NodeIndex {
        self.inner
            .node_indices()
            .find(|i| self.inner[*i] == id)
            .unwrap()
    }

    fn has_path(&self, src: NodeId, dst: NodeId) -> bool {
        if src == dst {
            return true;
        }
        petgraph::algo::has_path_connecting(
            &self.inner,
            self.idx(src),
            self.idx(dst),
            None,
        )
    }

    pub fn get_node(&self, id: NodeId) -> Option<&NodeDescriptor> {
        self.nodes.get(&id)
    }

    pub fn get_node_mut(&mut self, id: NodeId) -> Option<&mut NodeDescriptor> {
        self.nodes.get_mut(&id)
    }

    pub fn nodes(&self) -> impl Iterator<Item = (NodeId, &NodeDescriptor)> {
        self.nodes.iter().map(|(k, v)| (*k, v))
    }

    pub fn successors(&self, id: NodeId) -> Vec<NodeId> {
        self.inner
            .neighbors_directed(self.idx(id), petgraph::Direction::Outgoing)
            .map(|i| self.inner[i])
            .collect()
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn edge_count(&self) -> usize {
        self.inner.edge_count()
    }
}

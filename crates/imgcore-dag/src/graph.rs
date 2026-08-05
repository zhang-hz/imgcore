use petgraph::graph::DiGraph;
use petgraph::visit::EdgeRef;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use imgcore_ops_sdk::ImageOp;

use crate::errors::{DagError, DagResult};
use crate::node::NodeDescriptor;

/// Unique identifier for a node in a `Graph`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NodeId(pub u64);

/// A directed edge between two node ports in the graph.
///
/// An edge connects an output port on the source node to an input port on the
/// destination node. The optional `sync_id` allows multiple edges to be grouped
/// for synchronous execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Edge {
    /// Output port index on the source node.
    pub src_port: u8,
    /// Input port index on the destination node.
    pub dst_port: u8,
    /// Optional sync group identifier.
    pub sync_id: Option<u64>,
}

/// A directed acyclic graph (DAG) of image processing nodes.
///
/// `Graph` wraps a petgraph `DiGraph` and a `HashMap` of node descriptors.
/// It provides builder-style methods for adding/removing nodes and edges,
/// and supports cycle detection at connection time.
///
/// 注意（audit F20）：`Graph` 不可序列化——`inner`（全部边）与算子实例/缓存
/// 均被 `#[serde(skip)]` 排除，序列化会静默丢失全部边与算子。持久化请使用
/// [`crate::persistence::PersistedGraph`]；此处不再提供误导性的 `Serialize`。
#[derive(Default)]
pub struct Graph {
    pub(crate) inner: DiGraph<NodeId, Edge>,
    pub(crate) nodes: HashMap<NodeId, NodeDescriptor>,
    next_node: u64,
}

impl Graph {
    /// Create an empty graph.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a new node wrapping the given `ImageOp` and return its `NodeId`.
    pub fn add_node(&mut self, op: Box<dyn ImageOp>) -> NodeId {
        let id = NodeId(self.next_node);
        self.next_node += 1;
        let desc = NodeDescriptor::new(id, op);
        self.nodes.insert(id, desc);
        self.inner.add_node(id);
        id
    }

    /// Remove a node and all its incident edges from the graph.
    pub fn remove_node(&mut self, id: NodeId) {
        self.nodes.remove(&id);
        if let Some(idx) = self.inner.node_indices().find(|i| self.inner[*i] == id) {
            self.inner.remove_node(idx);
        }
    }

    /// Connect an output port on `src` to an input port on `dst`.
    ///
    /// Returns `Err(DagError::Cycle)` if the edge would create a cycle.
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
            self.idx(src)?,
            self.idx(dst)?,
            Edge {
                src_port,
                dst_port,
                sync_id: None,
            },
        );
        Ok(())
    }

    /// Remove all edges from `src` to `dst`.
    pub fn disconnect(&mut self, src: NodeId, dst: NodeId) {
        let Ok(src_idx) = self.idx(src) else { return };
        let Ok(dst_idx) = self.idx(dst) else { return };
        let edges: Vec<_> = self
            .inner
            .edges_connecting(src_idx, dst_idx)
            .map(|e| e.id())
            .collect();
        for e in edges {
            self.inner.remove_edge(e);
        }
    }

    pub(crate) fn idx(&self, id: NodeId) -> DagResult<petgraph::graph::NodeIndex> {
        self.inner
            .node_indices()
            .find(|i| self.inner[*i] == id)
            .ok_or(DagError::NodeNotFound { id: id.0 })
    }

    fn has_path(&self, src: NodeId, dst: NodeId) -> bool {
        if src == dst {
            return true;
        }
        let Ok(src_idx) = self.idx(src) else {
            return false;
        };
        let Ok(dst_idx) = self.idx(dst) else {
            return false;
        };
        petgraph::algo::has_path_connecting(&self.inner, src_idx, dst_idx, None)
    }

    /// Get a reference to a node's descriptor by its `NodeId`.
    pub fn get_node(&self, id: NodeId) -> Option<&NodeDescriptor> {
        self.nodes.get(&id)
    }

    /// Get a mutable reference to a node's descriptor by its `NodeId`.
    pub fn get_node_mut(&mut self, id: NodeId) -> Option<&mut NodeDescriptor> {
        self.nodes.get_mut(&id)
    }

    /// Iterate over all `(NodeId, NodeDescriptor)` pairs in the graph.
    pub fn nodes(&self) -> impl Iterator<Item = (NodeId, &NodeDescriptor)> {
        self.nodes.iter().map(|(k, v)| (*k, v))
    }

    /// Return the list of immediate successor `NodeId`s for a given node.
    pub fn successors(&self, id: NodeId) -> Vec<NodeId> {
        let Ok(idx) = self.idx(id) else {
            return Vec::new();
        };
        self.inner
            .neighbors_directed(idx, petgraph::Direction::Outgoing)
            .map(|i| self.inner[i])
            .collect()
    }

    /// Return the number of nodes in the graph.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Return the number of edges in the graph.
    pub fn edge_count(&self) -> usize {
        self.inner.edge_count()
    }

    /// Return the `(predecessor, dst_port)` pairs for a given node.
    ///
    /// 与 [`crate::executor::Graph::predecessors`] 的区别：携带边上的
    /// `dst_port`（audit F20——多输入节点必须按端口路由输入，不能按边序拼接）。
    pub fn predecessor_ports(&self, id: NodeId) -> Vec<(NodeId, u8)> {
        let Ok(idx) = self.idx(id) else {
            return Vec::new();
        };
        self.inner
            .edges_directed(idx, petgraph::Direction::Incoming)
            .map(|e| (self.inner[e.source()], e.weight().dst_port))
            .collect()
    }
}

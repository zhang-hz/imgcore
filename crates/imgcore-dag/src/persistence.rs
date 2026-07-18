use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::graph::{Edge, Graph, NodeId};

pub const PERSISTENCE_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedGraph {
    pub format_version: u32,
    pub nodes: Vec<PersistedNode>,
    pub edges: Vec<PersistedEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedNode {
    pub id: u64,
    pub op_id: String,
    pub params: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedEdge {
    pub src: u64,
    pub src_port: u8,
    pub dst: u64,
    pub dst_port: u8,
}

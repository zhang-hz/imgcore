use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

// Graph, NodeId, and Edge are referenced in docs/type signatures via the PersistedGraph struct.

/// Current format version for `PersistedGraph` serialization.
pub const PERSISTENCE_FORMAT_VERSION: u32 = 1;

/// A serializable snapshot of a pipeline graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedGraph {
    /// Format version for forward/backward compatibility.
    pub format_version: u32,
    /// List of persisted nodes.
    pub nodes: Vec<PersistedNode>,
    /// List of persisted edges.
    pub edges: Vec<PersistedEdge>,
}

/// A serializable representation of a single graph node.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedNode {
    /// Node identifier.
    pub id: u64,
    /// The unique operation type identifier (e.g. `"hue_rotate"`).
    pub op_id: String,
    /// Parameter values encoded as JSON.
    pub params: Value,
}

/// A serializable representation of a single directed edge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedEdge {
    /// Stable edge identifier.
    #[serde(default = "uuid_new")]
    pub id: Uuid,
    /// Source node ID.
    pub src: u64,
    /// Output port index on the source node.
    pub src_port: u8,
    /// Destination node ID.
    pub dst: u64,
    /// Input port index on the destination node.
    pub dst_port: u8,
}

fn uuid_new() -> Uuid {
    Uuid::new_v4()
}

impl Default for PersistedEdge {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            src: 0,
            src_port: 0,
            dst: 0,
            dst_port: 0,
        }
    }
}

impl Default for PersistedGraph {
    fn default() -> Self {
        Self {
            format_version: PERSISTENCE_FORMAT_VERSION,
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }
}

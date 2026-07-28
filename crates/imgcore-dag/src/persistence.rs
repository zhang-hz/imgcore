use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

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

/// 2D position for a node in the graph editor canvas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

/// A serializable representation of a single graph node.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedNode {
    pub id: Uuid,
    pub op_id: String,
    pub params: Value,
    /// Promoted from params._* to top-level field.
    pub label: Option<String>,
    pub enabled: bool,
    pub position: Option<Position>,
}

/// A serializable representation of a single directed edge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedEdge {
    #[serde(default = "uuid_new")]
    pub id: Uuid,
    pub src: Uuid,
    pub src_port: String,
    pub dst: Uuid,
    pub dst_port: String,
}

fn uuid_new() -> Uuid {
    Uuid::new_v4()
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

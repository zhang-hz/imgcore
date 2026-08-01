use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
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

impl PersistedGraph {
    /// 在现有边上追加 `src → dst` 一条候选边后是否会产生环（Kahn 拓扑检查）。
    ///
    /// `pipeline_connect_nodes` 在落边前调用（产品 bug B4 修复）；环存在时
    /// 命令返回 `cycle_detected` 错误码。仅涉及图中实际参与边的节点。
    pub fn would_create_cycle(&self, src: Uuid, dst: Uuid) -> bool {
        if src == dst {
            return true;
        }
        let mut adj: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        let mut indeg: HashMap<Uuid, usize> = HashMap::new();
        let mut add_edge = |a: Uuid, b: Uuid| {
            adj.entry(a).or_default().push(b);
            *indeg.entry(b).or_insert(0) += 1;
            indeg.entry(a).or_insert(0);
        };
        for e in &self.edges {
            add_edge(e.src, e.dst);
        }
        add_edge(src, dst);

        let mut queue: VecDeque<Uuid> = indeg
            .iter()
            .filter(|(_, d)| **d == 0)
            .map(|(n, _)| *n)
            .collect();
        let mut visited = 0usize;
        while let Some(n) = queue.pop_front() {
            visited += 1;
            if let Some(succs) = adj.get(&n) {
                for s in succs {
                    let d = indeg.get_mut(s).expect("edge target must be in indeg");
                    *d -= 1;
                    if *d == 0 {
                        queue.push_back(*s);
                    }
                }
            }
        }
        visited != indeg.len()
    }
}

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::ImageOp;
use serde_json::Value;

use crate::graph::NodeId;

/// Descriptor for a single node in the pipeline graph.
///
/// Holds the `ImageOp` instance, dirty/cache state, and the last known good
/// parameter snapshot for undo/redo support.
///
/// 注意（audit F20）：不可序列化——`op`（算子实例）与 `cached`（图像缓存）
/// 无法序列化，且持久化统一走 [`crate::persistence::PersistedGraph`]。
/// `last_good_params` 由 `Scheduler::process_node` 在每次成功求值后写入。
pub struct NodeDescriptor {
    /// Unique identifier of this node within the graph.
    pub id: NodeId,
    /// The image processing operation this node performs.
    pub op: Box<dyn ImageOp>,
    /// Whether this node needs re-evaluation (dirty flag).
    pub dirty: bool,
    /// Cached output images from the last evaluation.
    pub cached: Option<Vec<SharedImage>>,
    /// Snapshot of parameters from the last successful evaluation.
    pub last_good_params: Option<Value>,
}

impl NodeDescriptor {
    /// Create a new `NodeDescriptor` with the given `id` and `op`.
    ///
    /// The node starts as `dirty: true` with no cached output.
    pub fn new(id: NodeId, op: Box<dyn ImageOp>) -> Self {
        Self {
            id,
            op,
            dirty: true,
            cached: None,
            last_good_params: None,
        }
    }
}

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::ImageOp;
use serde::Serialize;
use serde_json::Value;

use crate::graph::NodeId;

/// Descriptor for a single node in the pipeline graph.
///
/// Holds the `ImageOp` instance, dirty/cache state, and the last known good
/// parameter snapshot for undo/redo support.
#[derive(Serialize)]
pub struct NodeDescriptor {
    /// Unique identifier of this node within the graph.
    pub id: NodeId,
    /// The image processing operation this node performs.
    #[serde(skip)]
    pub op: Box<dyn ImageOp>,
    /// Whether this node needs re-evaluation (dirty flag).
    pub dirty: bool,
    /// Cached output images from the last evaluation.
    #[serde(skip)]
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

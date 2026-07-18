use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::ImageOp;
use serde::Serialize;
use serde_json::Value;

use crate::graph::NodeId;

#[derive(Serialize)]
pub struct NodeDescriptor {
    pub id: NodeId,
    #[serde(skip)]
    pub op: Box<dyn ImageOp>,
    pub dirty: bool,
    #[serde(skip)]
    pub cached: Option<Vec<SharedImage>>,
    pub last_good_params: Option<Value>,
}

impl NodeDescriptor {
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

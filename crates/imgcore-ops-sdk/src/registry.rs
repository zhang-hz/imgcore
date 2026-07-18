use crate::BoxedImageOp;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OpDescriptor {
    pub id: String,
    pub display_name: String,
    pub category: OpCategory,
    pub schema_json: serde_json::Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpCategory { Input, Output, Filter, Transform, Geometry, Color, Metadata }

#[derive(Default)]
pub struct OpRegistry {
    by_id: BTreeMap<String, (BoxedImageOp, OpDescriptor)>,
}


impl OpRegistry {
    pub fn new() -> Self { Self::default() }
    pub fn register(&mut self, op: BoxedImageOp, desc: OpDescriptor) {
        self.by_id.insert(desc.id.clone(), (op, desc));
    }
    pub fn get(&self, id: &str) -> Option<&BoxedImageOp> {
        self.by_id.get(id).map(|(op, _)| op)
    }
    pub fn list(&self) -> Vec<OpDescriptor> {
        self.by_id.values().map(|(_, d)| d.clone()).collect()
    }
}

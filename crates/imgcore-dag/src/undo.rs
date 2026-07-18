use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::graph::NodeId;

#[derive(Clone, Serialize, Deserialize)]
pub struct Operation {
    pub kind: OpKind,
    pub node_id: Option<NodeId>,
    pub params_before: Option<Value>,
    pub params_after: Option<Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum OpKind {
    AddNode,
    RemoveNode,
    Connect,
    Disconnect,
    ParamChange,
}

#[derive(Serialize, Deserialize)]
pub struct UndoStack {
    entries: Vec<Operation>,
    redo: Vec<Operation>,
    max_entries: usize,
}

impl UndoStack {
    pub fn new(max: usize) -> Self {
        Self {
            entries: Vec::new(),
            redo: Vec::new(),
            max_entries: max,
        }
    }

    pub fn push(&mut self, op: Operation) {
        self.entries.push(op);
        self.redo.clear();
        if self.entries.len() > self.max_entries {
            self.entries.remove(0);
        }
    }

    pub fn undo(&mut self) -> Option<Operation> {
        let op = self.entries.pop()?;
        self.redo.push(op.clone());
        Some(op)
    }

    pub fn redo(&mut self) -> Option<Operation> {
        let op = self.redo.pop()?;
        self.entries.push(op.clone());
        Some(op)
    }
}

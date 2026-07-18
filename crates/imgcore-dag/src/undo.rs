use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::graph::NodeId;

/// A single undoable operation recorded by the undo stack.
#[derive(Clone, Serialize, Deserialize)]
pub struct Operation {
    /// Kind of operation performed.
    pub kind: OpKind,
    /// The node affected by this operation, if applicable.
    pub node_id: Option<NodeId>,
    /// Parameter snapshot before the change.
    pub params_before: Option<Value>,
    /// Parameter snapshot after the change.
    pub params_after: Option<Value>,
}

/// Classification of an undoable operation.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum OpKind {
    /// A node was added to the graph.
    AddNode,
    /// A node was removed from the graph.
    RemoveNode,
    /// An edge was added between two nodes.
    Connect,
    /// An edge was removed between two nodes.
    Disconnect,
    /// Parameters on a node were changed.
    ParamChange,
}

/// A bounded undo/redo stack for graph operations.
///
/// When a new operation is pushed, the redo list is cleared. When the stack
/// exceeds `max_entries`, the oldest entry is dropped.
#[derive(Serialize, Deserialize)]
pub struct UndoStack {
    entries: Vec<Operation>,
    redo: Vec<Operation>,
    max_entries: usize,
}

impl UndoStack {
    /// Create a new `UndoStack` that holds at most `max` entries.
    pub fn new(max: usize) -> Self {
        Self {
            entries: Vec::new(),
            redo: Vec::new(),
            max_entries: max,
        }
    }

    /// Push a new operation onto the undo stack and clear the redo stack.
    pub fn push(&mut self, op: Operation) {
        self.entries.push(op);
        self.redo.clear();
        if self.entries.len() > self.max_entries {
            self.entries.remove(0);
        }
    }

    /// Pop the most recent operation (undo) and move it to the redo stack.
    pub fn undo(&mut self) -> Option<Operation> {
        let op = self.entries.pop()?;
        self.redo.push(op.clone());
        Some(op)
    }

    /// Pop the most recent undone operation (redo) and move it back to the
    /// undo stack.
    pub fn redo(&mut self) -> Option<Operation> {
        let op = self.redo.pop()?;
        self.entries.push(op.clone());
        Some(op)
    }
}

//! E2E tests for Category 5: Persistence + Undo/Redo.
//!
//! Covers `PersistedGraph` serialization round-trips, format versioning,
//! `UndoStack` semantics (push / undo / redo / capacity / redo-clear), and
//! basic DAG node-ID uniqueness. Implemented per spec §8.10.

use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_dag::{
    persistence::{PersistedEdge, PersistedGraph, PersistedNode, PERSISTENCE_FORMAT_VERSION},
    undo::{OpKind, Operation, UndoStack},
    Graph, NodeId,
};
use imgcore_ops_sdk::MemoryInput;
use serde_json::json;
use std::sync::Arc;
use uuid::Uuid;

#[test]
fn e2e_c5_persistence_serialize_round_trip() {
    // Build a small empty PersistedGraph and round-trip via JSON.
    let persisted = PersistedGraph {
        format_version: PERSISTENCE_FORMAT_VERSION,
        nodes: vec![PersistedNode {
            id: Uuid::from_u128(42),
            op_id: "hue_rotate".into(),
            params: json!({"degrees": 90}),
            label: None,
            enabled: true,
            position: None,
        }],
        edges: vec![PersistedEdge {
            id: Uuid::new_v4(),
            src: Uuid::from_u128(42),
            src_port: "0".into(),
            dst: Uuid::from_u128(7),
            dst_port: "0".into(),
        }],
    };
    let json_str = serde_json::to_string(&persisted).expect("serialize");
    let restored: PersistedGraph = serde_json::from_str(&json_str).expect("deserialize");
    assert_eq!(restored.format_version, PERSISTENCE_FORMAT_VERSION);
    assert_eq!(restored.nodes.len(), 1);
    assert_eq!(restored.nodes[0].id, Uuid::from_u128(42));
    assert_eq!(restored.edges.len(), 1);
}

#[test]
fn e2e_c5_undo_stack_push_pop() {
    let mut stack = UndoStack::new(100);
    let op = Operation {
        kind: OpKind::ParamChange,
        node_id: Some(NodeId(0)),
        params_before: None,
        params_after: None,
    };
    stack.push(op);
    let popped = stack.undo();
    assert!(popped.is_some(), "undo returns the just-pushed operation");
}

#[test]
fn e2e_c5_undo_redo_cycle() {
    let mut stack = UndoStack::new(100);
    for i in 0..5 {
        stack.push(Operation {
            kind: OpKind::AddNode,
            node_id: Some(NodeId(i)),
            params_before: None,
            params_after: None,
        });
    }
    // Three undos → entries should still be redoable.
    for _ in 0..3 {
        assert!(stack.undo().is_some());
    }
    assert!(
        stack.redo().is_some(),
        "redo should bring back the most recent undone op"
    );
}

#[test]
fn e2e_c5_undo_stack_max_size() {
    let mut stack = UndoStack::new(3);
    for i in 0..10 {
        stack.push(Operation {
            kind: OpKind::AddNode,
            node_id: Some(NodeId(i as u64)),
            params_before: None,
            params_after: None,
        });
    }
    // After pushing 10 ops with max=3, we should be able to undo exactly 3
    // times; the 4th undo returns None.
    assert!(stack.undo().is_some());
    assert!(stack.undo().is_some());
    assert!(stack.undo().is_some());
    assert!(
        stack.undo().is_none(),
        "extra undos beyond the capacity should yield None"
    );
}

#[test]
fn e2e_c5_redo_cleared_on_new_push() {
    let mut stack = UndoStack::new(100);
    stack.push(Operation {
        kind: OpKind::AddNode,
        node_id: Some(NodeId(0)),
        params_before: None,
        params_after: None,
    });
    let _ = stack.undo();
    stack.push(Operation {
        kind: OpKind::AddNode,
        node_id: Some(NodeId(1)),
        params_before: None,
        params_after: None,
    });
    // Redo stack must be empty after a fresh push.
    assert!(
        stack.redo().is_none(),
        "a new push must clear the redo stack"
    );
}

#[test]
fn e2e_c5_persistence_json_format_version() {
    assert_eq!(
        PERSISTENCE_FORMAT_VERSION, 1,
        "expected persistence format version constant to remain 1"
    );
}

#[test]
fn e2e_c5_graph_node_id_uniqueness() {
    let mut g = Graph::new();
    let img = Arc::new(ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap());
    let a = g.add_node(Box::new(MemoryInput::new("a", Arc::clone(&img))));
    let b = g.add_node(Box::new(MemoryInput::new("b", img)));
    assert_ne!(a, b, "each call to add_node must produce a unique NodeId");
}

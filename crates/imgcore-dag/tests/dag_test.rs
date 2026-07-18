use std::sync::Arc;

use imgcore_buffer::{ColorSpaceTag, ImageF32};

#[test]
fn test_empty_graph() {
    let g = imgcore_dag::Graph::new();
    assert_eq!(g.node_count(), 0);
    assert_eq!(g.edge_count(), 0);
}

#[test]
fn test_add_node() {
    let mut g = imgcore_dag::Graph::new();
    // Use MemoryInput as a test operator
    let img = Arc::new(
        ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap(),
    );
    let op = Box::new(imgcore_ops_sdk::MemoryInput::new("test_in", img));
    let id = g.add_node(op);
    assert_eq!(g.node_count(), 1);
    assert!(g.get_node(id).is_some());
}

#[test]
fn test_connect_no_cycle() {
    let mut g = imgcore_dag::Graph::new();
    let img = Arc::new(
        ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap(),
    );
    let a =
        g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new("a", Arc::clone(&img))));
    let b =
        g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new("b", img)));
    assert!(g.connect(a, 0, b, 0).is_ok());
    // cycle should fail
    assert!(g.connect(b, 0, a, 0).is_err());
}

#[test]
fn test_topological_order() {
    let mut g = imgcore_dag::Graph::new();
    let img = Arc::new(
        ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap(),
    );
    let a =
        g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new("a", Arc::clone(&img))));
    let b =
        g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new("b", img)));
    g.connect(a, 0, b, 0).unwrap();
    let order = imgcore_dag::topology::topo_order(&g).unwrap();
    assert_eq!(order, vec![a, b]);
}

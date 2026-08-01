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
    let img = Arc::new(ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap());
    let op = Box::new(imgcore_ops_sdk::MemoryInput::new("test_in", img));
    let id = g.add_node(op);
    assert_eq!(g.node_count(), 1);
    assert!(g.get_node(id).is_some());
}

#[test]
fn test_connect_no_cycle() {
    let mut g = imgcore_dag::Graph::new();
    let img = Arc::new(ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap());
    let a = g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new(
        "a",
        Arc::clone(&img),
    )));
    let b = g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new("b", img)));
    assert!(g.connect(a, 0, b, 0).is_ok());
    // cycle should fail
    assert!(g.connect(b, 0, a, 0).is_err());
}

#[test]
fn test_topological_order() {
    let mut g = imgcore_dag::Graph::new();
    let img = Arc::new(ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap());
    let a = g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new(
        "a",
        Arc::clone(&img),
    )));
    let b = g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new("b", img)));
    g.connect(a, 0, b, 0).unwrap();
    let order = imgcore_dag::topology::topo_order(&g).unwrap();
    assert_eq!(order, vec![a, b]);
}

// ===== PersistedGraph::would_create_cycle（B4） =====

fn node(id: u32) -> uuid::Uuid {
    uuid::Uuid::from_u128(id as u128)
}

fn edge(src: u32, dst: u32) -> imgcore_dag::persistence::PersistedEdge {
    imgcore_dag::persistence::PersistedEdge {
        id: uuid::Uuid::new_v4(),
        src: node(src),
        src_port: "output".into(),
        dst: node(dst),
        dst_port: "input".into(),
    }
}

#[test]
fn test_would_create_cycle_linear_chain_ok() {
    let mut g = imgcore_dag::persistence::PersistedGraph::default();
    g.edges.push(edge(1, 2));
    g.edges.push(edge(2, 3));
    // 3 -> 4 不产生环
    assert!(!g.would_create_cycle(node(3), node(4)));
    // 2 -> 3 已存在 → 重复边仍不产生环（重复边由命令层 duplicate_edge 拒绝）
    assert!(!g.would_create_cycle(node(2), node(3)));
}

#[test]
fn test_would_create_cycle_back_edge_detected() {
    let mut g = imgcore_dag::persistence::PersistedGraph::default();
    g.edges.push(edge(1, 2));
    g.edges.push(edge(2, 3));
    // 3 -> 1 回边 → 环
    assert!(g.would_create_cycle(node(3), node(1)));
    // 1 -> 1 自环 → 环
    assert!(g.would_create_cycle(node(1), node(1)));
}

#[test]
fn test_would_create_cycle_parallel_paths() {
    let mut g = imgcore_dag::persistence::PersistedGraph::default();
    g.edges.push(edge(1, 3));
    g.edges.push(edge(2, 3));
    // 3 -> 1 只经一条路径成环 → 环
    assert!(g.would_create_cycle(node(3), node(1)));
    // 3 -> 2 同 → 环
    assert!(g.would_create_cycle(node(3), node(2)));
    // 3 -> 4（新节点）无环
    assert!(!g.would_create_cycle(node(3), node(4)));
}

#[test]
fn test_would_create_cycle_isolated_nodes_ignored() {
    let mut g = imgcore_dag::persistence::PersistedGraph::default();
    g.edges.push(edge(1, 2));
    // 未参与边的孤立节点 9/10 互连不产生环
    assert!(!g.would_create_cycle(node(9), node(10)));
}

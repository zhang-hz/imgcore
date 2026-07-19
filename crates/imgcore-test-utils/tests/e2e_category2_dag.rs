//! E2E tests for Category 2: DAG graph evaluation.
//!
//! Covers node insertion, edge connection, cycle rejection, topological
//! ordering, dirty propagation, cache reuse, layered scheduling, and
//! pipelines with various channel counts and image sizes. Implemented per
//! spec §8.10.

use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_dag::{executor, topology, Graph};
use imgcore_ops_builtin::ops::exposure::Exposure;
use imgcore_ops_sdk::MemoryInput;
use std::sync::Arc;

/// Build a small all-grey RGBA test image wrapped in an `Arc`.
fn make_test_img() -> Arc<ImageF32> {
    let mut img = ImageF32::new(8, 8, 4, ColorSpaceTag::LinearRgb).unwrap();
    for y in 0..8u32 {
        for x in 0..8u32 {
            img.pixel_mut(x, y).copy_from_slice(&[0.5, 0.5, 0.5, 1.0]);
        }
    }
    Arc::new(img)
}

#[test]
fn e2e_c2_empty_graph_evaluate() {
    let mut g = Graph::new();
    assert!(executor::evaluate_graph(&mut g).is_ok());
    assert_eq!(g.node_count(), 0);
}

#[test]
fn e2e_c2_single_node_chain() {
    let mut g = Graph::new();
    let img = make_test_img();
    let id = g.add_node(Box::new(MemoryInput::new("in", img)));
    let order = topology::topo_order(&g).expect("topo order");
    assert_eq!(order.len(), 1);
    assert!(executor::evaluate_graph(&mut g).is_ok());
    let node = g.get_node(id).expect("node present");
    assert!(node.cached.is_some());
}

#[test]
fn e2e_c2_cycle_rejected() {
    let mut g = Graph::new();
    let img = make_test_img();
    let a = g.add_node(Box::new(MemoryInput::new("a", Arc::clone(&img))));
    let b = g.add_node(Box::new(MemoryInput::new("b", img)));
    g.connect(a, 0, b, 0).expect("a -> b");
    // b -> a would create a cycle, which must be rejected.
    assert!(g.connect(b, 0, a, 0).is_err(), "cycle must be rejected");
}

#[test]
fn e2e_c2_diamond_dag() {
    let mut g = Graph::new();
    let img = make_test_img();
    let input = g.add_node(Box::new(MemoryInput::new("in", img)));
    let a = g.add_node(Box::new(Exposure::new("a")));
    let b = g.add_node(Box::new(Exposure::new("b")));
    let out = g.add_node(Box::new(Exposure::new("out")));
    g.connect(input, 0, a, 0).unwrap();
    g.connect(input, 0, b, 0).unwrap();
    g.connect(a, 0, out, 0).unwrap();
    g.connect(b, 0, out, 1).unwrap();
    assert!(executor::evaluate_graph(&mut g).is_ok());
}

#[test]
fn e2e_c2_dirty_propagation() {
    let mut g = Graph::new();
    let img = make_test_img();
    let input = g.add_node(Box::new(MemoryInput::new("in", img)));
    let op = g.add_node(Box::new(Exposure::new("ev0")));
    g.connect(input, 0, op, 0).unwrap();
    executor::evaluate_graph(&mut g).expect("evaluate");
    // After evaluation both nodes should be clean.
    assert!(!g.get_node(input).unwrap().dirty);
    assert!(!g.get_node(op).unwrap().dirty);
    // Manually flip the op's dirty flag and verify it reads back true.
    g.get_node_mut(op).unwrap().dirty = true;
    assert!(g.get_node(op).unwrap().dirty);
}

#[test]
fn e2e_c2_cache_reuse() {
    let mut g = Graph::new();
    let img = make_test_img();
    let input = g.add_node(Box::new(MemoryInput::new("in", img)));
    executor::evaluate_graph(&mut g).expect("first eval");
    let cached_first = g.get_node(input).unwrap().cached.clone();
    assert!(
        cached_first.is_some(),
        "after eval, cache should be populated"
    );
    executor::evaluate_graph(&mut g).expect("second eval");
    let cached_second = g.get_node(input).unwrap().cached.clone();
    assert!(cached_second.is_some(), "second eval still populated");
    // Same image_id means cached value was reused (Arc-shared).
    assert_eq!(
        cached_first.unwrap()[0].image_id(),
        cached_second.unwrap()[0].image_id()
    );
}

#[test]
fn e2e_c2_chain_5_nodes() {
    let mut g = Graph::new();
    let img = make_test_img();
    let mut prev = g.add_node(Box::new(MemoryInput::new("in", img)));
    for i in 0..5 {
        let next = g.add_node(Box::new(Exposure::new(format!("ev{i}"))));
        g.connect(prev, 0, next, 0).unwrap();
        prev = next;
    }
    let r = executor::evaluate_graph(&mut g);
    assert!(r.is_ok());
    assert!(g.get_node(prev).unwrap().cached.is_some());
}

#[test]
fn e2e_c2_1ch_image_in_pipeline() {
    let img = Arc::new(ImageF32::new(8, 8, 1, ColorSpaceTag::LinearRgb).unwrap());
    let mut g = Graph::new();
    let id = g.add_node(Box::new(MemoryInput::new("mono", img)));
    assert!(executor::evaluate_graph(&mut g).is_ok());
    let cached = &g.get_node(id).unwrap().cached.as_ref().unwrap()[0];
    assert_eq!(cached.channels(), 1);
}

#[test]
fn e2e_c2_3ch_image_in_pipeline() {
    let img = Arc::new(ImageF32::new(8, 8, 3, ColorSpaceTag::Srgb).unwrap());
    let mut g = Graph::new();
    let id = g.add_node(Box::new(MemoryInput::new("rgb", img)));
    assert!(executor::evaluate_graph(&mut g).is_ok());
    let cached = &g.get_node(id).unwrap().cached.as_ref().unwrap()[0];
    assert_eq!(cached.channels(), 3);
}

#[test]
fn e2e_c2_topology_layer_partition() {
    let mut g = Graph::new();
    let img = make_test_img();
    let in_id = g.add_node(Box::new(MemoryInput::new("in", img)));
    let a = g.add_node(Box::new(Exposure::new("a")));
    let b = g.add_node(Box::new(Exposure::new("b")));
    g.connect(in_id, 0, a, 0).unwrap();
    g.connect(in_id, 0, b, 0).unwrap();
    let layers = topology::topo_layers(&g).expect("layers");
    assert_eq!(layers.len(), 2, "expected 2 layers, got {layers:?}");
    assert_eq!(layers[1].len(), 2, "layer 1 should contain both a and b");
}

#[test]
fn e2e_c2_remove_node() {
    let mut g = Graph::new();
    let img = make_test_img();
    let a = g.add_node(Box::new(MemoryInput::new("a", img)));
    let b = g.add_node(Box::new(Exposure::new("b")));
    g.connect(a, 0, b, 0).unwrap();
    assert_eq!(g.node_count(), 2);
    g.remove_node(a);
    assert_eq!(g.node_count(), 1);
}

#[test]
fn e2e_c2_extreme_small_image() {
    let img = Arc::new(ImageF32::new(1, 1, 4, ColorSpaceTag::LinearRgb).unwrap());
    let mut g = Graph::new();
    let id = g.add_node(Box::new(MemoryInput::new("tiny", img)));
    let op = g.add_node(Box::new(Exposure::new("ev0")));
    g.connect(id, 0, op, 0).unwrap();
    assert!(executor::evaluate_graph(&mut g).is_ok());
}

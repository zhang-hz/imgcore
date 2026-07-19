use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_dag::{Graph, NodeId};
use imgcore_ops_builtin::ops::exposure::Exposure;
use imgcore_ops_sdk::MemoryInput;
use proptest::prelude::*;
use std::sync::Arc;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    #[test]
    fn node_id_uniqueness(n in 1usize..50) {
        let mut g = Graph::new();
        let img = Arc::new(ImageF32::new(4, 4, 4, ColorSpaceTag::Srgb).unwrap());
        let mut ids: Vec<NodeId> = Vec::new();
        for i in 0..n {
            ids.push(g.add_node(Box::new(MemoryInput::new(
                format!("n{i}"),
                Arc::clone(&img),
            ))));
        }
        // All IDs unique
        let mut raw: Vec<u64> = ids.iter().map(|id| id.0).collect();
        raw.sort();
        raw.dedup();
        prop_assert_eq!(raw.len(), ids.len(), "duplicate node IDs detected");
    }

    #[test]
    fn linear_chain_evaluates(
        len in 1usize..10,
    ) {
        let mut g = Graph::new();
        let img = Arc::new(ImageF32::new(8, 8, 4, ColorSpaceTag::Srgb).unwrap());
        let mut prev = g.add_node(Box::new(MemoryInput::new("in", img)));
        for _ in 0..len {
            let next = g.add_node(Box::new(Exposure::new("e")));
            g.connect(prev, 0, next, 0).unwrap();
            prev = next;
        }
        prop_assert!(imgcore_dag::executor::evaluate_graph(&mut g).is_ok());
    }
}

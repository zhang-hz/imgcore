use criterion::{black_box, criterion_group, criterion_main, Criterion};
use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_dag::executor::evaluate_graph;
use imgcore_dag::Graph;
use imgcore_ops_builtin::ops::{
    color_space::ColorSpace, contrast::Contrast, exposure::Exposure, levels::Levels,
    tone_curve::ToneCurve, white_balance::WhiteBalance,
};
use imgcore_ops_sdk::{ImageOp, MemoryInput};
use std::sync::Arc;

/// Graph construction + topological ordering cost (no image processing).
fn bench_dag_eval(c: &mut Criterion) {
    let mut g = Graph::new();
    let img = Arc::new(ImageF32::new(1920, 1080, 4, ColorSpaceTag::LinearRgb).unwrap());
    let n1 = g.add_node(Box::new(MemoryInput::new("in", img)));
    let n2 = g.add_node(Box::new(Exposure::new("exposure")));
    g.connect(n1, 0, n2, 0).unwrap();

    c.bench_function("dag_eval_2_nodes", |b| {
        b.iter(|| {
            let mut g2 = Graph::new();
            let img2 = Arc::new(ImageF32::new(1920, 1080, 4, ColorSpaceTag::LinearRgb).unwrap());
            let n1 = g2.add_node(Box::new(MemoryInput::new("in", img2)));
            let n2 = g2.add_node(Box::new(Exposure::new("exposure")));
            g2.connect(n1, 0, n2, 0).unwrap();
            let _ = imgcore_dag::topology::topo_order(&g2);
        })
    });
}

/// Full graph evaluation: a 10-node chain (input + 9 ops) processed through
/// `evaluate_graph`, including dirty marking and output caching per node.
#[allow(clippy::unit_arg)] // evaluate_graph 返回 ()，black_box 仅防止调用被优化消除
fn bench_dag_eval_10_nodes(c: &mut Criterion) {
    let mut g = Graph::new();
    let img = Arc::new(ImageF32::new(1920, 1080, 4, ColorSpaceTag::LinearRgb).unwrap());
    let n_in = g.add_node(Box::new(MemoryInput::new("in", img)));

    let ops: Vec<Box<dyn ImageOp>> = vec![
        Box::new(Exposure::new("exposure")),
        Box::new(Contrast::new("contrast")),
        Box::new(WhiteBalance::new("white_balance")),
        Box::new(Levels::new("levels")),
        Box::new(ToneCurve::new("tone_curve")),
        Box::new(ColorSpace::new("color_space")),
        Box::new(Exposure::new("exposure_2")),
        Box::new(Contrast::new("contrast_2")),
        Box::new(ToneCurve::new("tone_curve_2")),
    ];

    let mut prev = n_in;
    for op in ops {
        let n = g.add_node(op);
        g.connect(prev, 0, n, 0).unwrap();
        prev = n;
    }
    assert_eq!(g.node_count(), 10, "expected a 10-node graph");

    c.bench_function("dag_eval_10_nodes", |b| {
        b.iter(|| {
            // Mark every node dirty so each iteration re-evaluates the full chain.
            let ids: Vec<_> = g.nodes().map(|(id, _)| id).collect();
            for id in ids {
                g.get_node_mut(id).unwrap().dirty = true;
            }
            black_box(evaluate_graph(&mut g).unwrap());
        })
    });
}

criterion_group!(dag_benches, bench_dag_eval, bench_dag_eval_10_nodes);
criterion_main!(dag_benches);

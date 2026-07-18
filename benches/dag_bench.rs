use criterion::{criterion_group, criterion_main, Criterion};
use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_dag::Graph;
use imgcore_ops_builtin::ops::exposure::Exposure;
use imgcore_ops_sdk::MemoryInput;
use std::sync::Arc;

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

criterion_group!(dag_benches, bench_dag_eval);
criterion_main!(dag_benches);

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_ops_builtin::ops::exposure::Exposure;
use imgcore_ops_sdk::ImageOp;
use std::sync::Arc;

fn bench_exposure(c: &mut Criterion) {
    let mut img = ImageF32::new(1920, 1080, 4, ColorSpaceTag::LinearRgb).unwrap();
    for y in 0..1080 {
        for x in 0..1920 {
            img.pixel_mut(x, y).copy_from_slice(&[0.5, 0.5, 0.5, 1.0]);
        }
    }
    let shared = Arc::new(img);
    let exposure = Exposure::new("exposure");
    let mut ctx = imgcore_ops_sdk::OpContext::new().unwrap();

    c.bench_function("exposure_1920x1080", |b| {
        b.iter(|| {
            let _ = black_box(exposure.process(&mut ctx, &[Arc::clone(&shared)]));
        })
    });
}

criterion_group!(benches, bench_exposure);
criterion_main!(benches);

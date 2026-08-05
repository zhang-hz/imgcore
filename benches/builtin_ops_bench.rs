use criterion::{black_box, criterion_group, criterion_main, Criterion};
use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_ops_builtin::ops::{
    contrast::Contrast, exposure::Exposure, levels::Levels, tone_curve::ToneCurve,
};
use imgcore_ops_sdk::ImageOp;
use std::sync::Arc;

fn make_rgba_1920x1080() -> Arc<ImageF32> {
    let mut img = ImageF32::new(1920, 1080, 4, ColorSpaceTag::LinearRgb).unwrap();
    for y in 0..1080 {
        for x in 0..1920 {
            let fx = x as f32 / 1920.0;
            let fy = y as f32 / 1080.0;
            img.pixel_mut(x, y)
                .copy_from_slice(&[fx, fy, 1.0 - fy, 1.0]);
        }
    }
    Arc::new(img)
}

fn bench_exposure(c: &mut Criterion) {
    let template = make_rgba_1920x1080();
    let mut ctx = imgcore_ops_sdk::OpContext::new().unwrap();
    let op = Exposure::new("exposure");

    c.bench_function("exposure_1920x1080_safe", |b| {
        b.iter(|| {
            let _ = black_box(op.process(&mut ctx, &[Arc::clone(&template)]));
        })
    });

    // Lower-level: scalar path
    c.bench_function("exposure_1920x1080_scalar", |b| {
        b.iter(|| {
            let mut img = (*template).clone();
            imgcore_ops_builtin::ops::exposure::apply_exposure_scalar(&mut img, 2.0);
            black_box(img);
        })
    });

    // Lower-level: SSE path (when compiled with SSE2)
    c.bench_function("exposure_1920x1080_sse", |b| {
        b.iter(|| {
            let mut img = (*template).clone();
            // SAFETY: SSE2 baseline on x86_64.
            #[cfg(target_arch = "x86_64")]
            unsafe {
                imgcore_ops_builtin::ops::exposure::apply_exposure_sse(&mut img, 2.0);
            }
            #[cfg(not(target_arch = "x86_64"))]
            imgcore_ops_builtin::ops::exposure::apply_exposure_scalar(&mut img, 2.0);
            black_box(img);
        })
    });
}

fn bench_levels(c: &mut Criterion) {
    let template = make_rgba_1920x1080();
    let mut ctx = imgcore_ops_sdk::OpContext::new().unwrap();
    let op = Levels::new("levels");

    c.bench_function("levels_1920x1080_safe", |b| {
        b.iter(|| {
            let _ = black_box(op.process(&mut ctx, &[Arc::clone(&template)]));
        })
    });

    c.bench_function("levels_1920x1080_scalar", |b| {
        b.iter(|| {
            let mut img = (*template).clone();
            imgcore_ops_builtin::ops::levels::apply_levels_scalar(&mut img, 0.1, 1.25, 1.4);
            black_box(img);
        })
    });
}

fn bench_contrast(c: &mut Criterion) {
    let template = make_rgba_1920x1080();
    let mut ctx = imgcore_ops_sdk::OpContext::new().unwrap();
    let op = Contrast::new("contrast");

    c.bench_function("contrast_1920x1080_safe", |b| {
        b.iter(|| {
            let _ = black_box(op.process(&mut ctx, &[Arc::clone(&template)]));
        })
    });

    c.bench_function("contrast_1920x1080_scalar", |b| {
        b.iter(|| {
            let mut img = (*template).clone();
            imgcore_ops_builtin::ops::contrast::apply_contrast_sat_scalar(&mut img, 0.25, 0.15, 0.0);
            black_box(img);
        })
    });
}

fn bench_tone_curve(c: &mut Criterion) {
    let template = make_rgba_1920x1080();
    let mut ctx = imgcore_ops_sdk::OpContext::new().unwrap();
    let mut op = ToneCurve::new("tone_curve");
    // audit F28：此前 _curve 死变量从未使用——实际构造非恒等 LUT 参数
    //（非平凡曲线），使基准测量真实的 LUT 插值开销而非恒等捷径。
    let curve: [f32; 7] = [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0];
    op.set_params(serde_json::json!({
        "curve_r": curve,
        "curve_g": curve,
        "curve_b": curve,
    }))
    .expect("tone curve params must validate");

    c.bench_function("tone_curve_1920x1080_safe", |b| {
        b.iter(|| {
            let _ = black_box(op.process(&mut ctx, &[Arc::clone(&template)]));
        })
    });
}

criterion_group!(
    benches,
    bench_exposure,
    bench_levels,
    bench_contrast,
    bench_tone_curve
);
criterion_main!(benches);

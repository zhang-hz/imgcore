use criterion::{black_box, criterion_group, criterion_main, Criterion};
use imgcore_io::readers::standard::StdImageReader;
use imgcore_io::ImageReader;

/// audit F28：4×4 像素 JPEG 夹具测不到真实解码开销——bench 前用 image crate
/// 生成 1920×1080 渐变 JPEG 到系统临时目录（迭代外一次性生成，不进测量循环；
/// 已有文件则复用，不重复生成）。
fn ensure_real_size_jpeg_fixture() -> std::path::PathBuf {
    let path = std::env::temp_dir().join("imgcore_io_bench_1920x1080.jpg");
    if path.exists() {
        return path;
    }
    let img = image::RgbImage::from_fn(1920, 1080, |x, y| {
        image::Rgb([
            (x % 256) as u8,
            ((y * 255) / 1080) as u8,
            (((x + y) * 255) / (1920 + 1080)) as u8,
        ])
    });
    img.save(&path)
        .expect("生成 1920×1080 JPEG 基准夹具失败");
    path
}

fn bench_decode_jpeg(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let reader = StdImageReader;
    // 真实尺寸夹具（1920×1080 渐变 JPEG，非 4×4 玩具图）
    let sample_path = ensure_real_size_jpeg_fixture();
    c.bench_function("decode_jpeg_std_1920x1080", |b| {
        b.iter(|| {
            let _ = rt.block_on(reader.read(black_box(&sample_path), &serde_json::json!({})));
        });
    });
}

criterion_group!(benches, bench_decode_jpeg);
criterion_main!(benches);

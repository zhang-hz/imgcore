use criterion::{black_box, criterion_group, criterion_main, Criterion};
use imgcore_io::readers::standard::StdImageReader;
use imgcore_io::ImageReader;

fn bench_decode_jpeg(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let reader = StdImageReader;
    let path = std::path::Path::new("tests/fixtures/sample.jpg");
    if !path.exists() {
        return;
    }
    c.bench_function("decode_jpeg_std", |b| {
        b.iter(|| {
            let _ = rt.block_on(reader.read(black_box(path), &serde_json::json!({})));
        });
    });
}

criterion_group!(benches, bench_decode_jpeg);
criterion_main!(benches);

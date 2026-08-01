//! T4a 验收：进度序列 / pause-resume / cancel 清理 / 真实输出（数学验证）
//!
//! 四个测试：
//! 1. `progress_sequence_monotonic` — 逐文件进度事件 done 单调递增至 total，输出真实落盘；
//! 2. `pause_stalls_then_resumes` — 暂停后不启动新文件，恢复后继续完成；
//! 3. `cancel_cleans_written_files` — 取消时清理已写文件，run 返回 Err(Cancelled)；
//! 4. `output_pixels_real_math` — 0.25/0.5/0.75 灰 → exposure +1EV → 输出 ≈ 2× 输入
//!    （8-bit 量化容差 1e-4），证明非 pass-through。
use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_dag::persistence::{PersistedGraph, PersistedNode};
use imgcore_io::registry::register_all_builtin;
use imgcore_io::CodecRegistry;
use imgcore_state::Preset;
use imgcore_tasks::{BatchError, BatchScheduler};
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

/// 用真实 StdImageWriter 写一个纯灰 PNG（v 为 0..1 灰度，全图 RGBA=(v,v,v,1)）。
async fn gray_file(dir: &std::path::Path, name: &str, v: f32) -> PathBuf {
    let mut img = ImageF32::new(8, 8, 4, ColorSpaceTag::Srgb).unwrap();
    for y in 0..8 {
        for x in 0..8 {
            img.pixel_mut(x, y).copy_from_slice(&[v, v, v, 1.0]);
        }
    }
    let mut registry = CodecRegistry::new();
    register_all_builtin(&mut registry);
    let meta = imgcore_meta::MetaDataBag::new();
    let path = dir.join(name);
    registry.write(&path, &Arc::new(img), &meta).await.unwrap();
    path
}

fn exposure_preset() -> Preset {
    let mut graph = PersistedGraph::default();
    graph.nodes.push(PersistedNode {
        id: Uuid::new_v4(),
        op_id: "image.exposure".into(),
        params: serde_json::json!({ "ev": 1.0 }),
        label: None,
        enabled: true,
        position: None,
    });
    Preset::new("e2e-exposure", graph)
}

fn real_registry() -> Arc<CodecRegistry> {
    let mut registry = CodecRegistry::new();
    register_all_builtin(&mut registry);
    Arc::new(registry)
}

#[tokio::test]
async fn progress_sequence_monotonic() {
    let dir = std::env::temp_dir().join(format!("imgcore-batch-real-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files = vec![
        (
            Uuid::new_v4(),
            gray_file(&dir, "a.png", 0.25).await,
            dir.join("a_out.png"),
        ),
        (
            Uuid::new_v4(),
            gray_file(&dir, "b.png", 0.5).await,
            dir.join("b_out.png"),
        ),
        (
            Uuid::new_v4(),
            gray_file(&dir, "c.png", 0.75).await,
            dir.join("c_out.png"),
        ),
    ];
    let scheduler = BatchScheduler::new(real_registry());
    let mut rx = scheduler.progress.subscribe();
    let preset = Arc::new(exposure_preset());
    let failed = scheduler
        .run(Uuid::new_v4(), preset, files.clone())
        .await
        .unwrap();
    assert!(failed.is_empty(), "全部文件应成功: {failed:?}");
    // 进度事件：done 单调递增至 total
    let mut done_seen = vec![];
    while let Ok(p) = rx.try_recv() {
        done_seen.push(p.done);
    }
    assert_eq!(
        done_seen.last(),
        Some(&3),
        "最终 done 应为 total=3: {done_seen:?}"
    );
    assert!(
        done_seen.windows(2).all(|w| w[0] <= w[1]),
        "done 必须单调不减"
    );
    // 输出真实落盘
    for (_, _, out) in &files {
        assert!(out.exists(), "{out:?} 必须落盘");
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn pause_stalls_then_resumes() {
    // 暂停语义：pause 置位后，scheduler 不启动新文件（当前文件完成后停滞）
    let dir = std::env::temp_dir().join(format!("imgcore-batch-pause-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files = vec![
        (
            Uuid::new_v4(),
            gray_file(&dir, "a.png", 0.25).await,
            dir.join("a_out.png"),
        ),
        (
            Uuid::new_v4(),
            gray_file(&dir, "b.png", 0.5).await,
            dir.join("b_out.png"),
        ),
    ];
    let scheduler = BatchScheduler::new(real_registry());
    scheduler.pause.pause();
    let preset = Arc::new(exposure_preset());
    let handle = tokio::spawn({
        let s = scheduler.clone();
        let p = preset.clone();
        let fs = files.clone();
        async move { s.run(Uuid::new_v4(), p, fs).await }
    });
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    // 暂停期间不应有输出落盘
    for (_, _, out) in &files {
        assert!(!out.exists(), "暂停期间 {out:?} 不应被写出");
    }
    scheduler.pause.resume();
    let result = handle.await.unwrap().unwrap();
    assert!(result.is_empty());
    for (_, _, out) in &files {
        assert!(out.exists(), "{out:?} 必须落盘");
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn cancel_cleans_written_files() {
    // 取消语义：部分文件已写盘时取消 → 已写文件被清理，run 返回 Err(Cancelled)
    let dir = std::env::temp_dir().join(format!("imgcore-batch-cancel-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut files = Vec::new();
    for i in 0..16 {
        files.push((
            Uuid::new_v4(),
            gray_file(&dir, &format!("f{i}.png"), 0.25).await,
            dir.join(format!("f{i}_out.png")),
        ));
    }
    let scheduler = BatchScheduler::new(real_registry());
    let cancel = scheduler.cancel.clone();
    let mut rx = scheduler.progress.subscribe();
    let preset = Arc::new(exposure_preset());
    let handle = tokio::spawn({
        let s = scheduler.clone();
        let p = preset.clone();
        let fs = files.clone();
        async move { s.run(Uuid::new_v4(), p, fs).await }
    });
    // 等第一个文件完成（进度事件），保证 written 非空后再取消
    let first = rx.recv().await.unwrap();
    assert!(first.done >= 1, "首个进度事件 done 应 ≥ 1");
    cancel.cancel();
    let result = handle.await.unwrap();
    assert!(
        matches!(result, Err(BatchError::Cancelled)),
        "取消应返回 Err(Cancelled): {result:?}"
    );
    // 已写文件全部清理：written 跟踪清空，输出不残留
    assert!(scheduler.written_paths().is_empty(), "written 跟踪应已清空");
    for (_, _, out) in &files {
        assert!(!out.exists(), "已写输出 {out:?} 应被取消清理");
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn tiff_single_item_batch_succeeds() {
    // B3 回归：真实 TIFF fixture（IFD0 10 条目、无 DNGVersion tag）单文件批处理。
    // 修复前 FormatDetector 仅凭 "IFD0 count >= 8" 将其误判为 dng → LibRawReader
    // 解码失败（libraw error: -2）→ 单文件批次 failed。
    let manifest = PathBuf::from(std::env!("CARGO_MANIFEST_DIR"));
    let fixture = manifest
        .parent()
        .expect("crates/")
        .parent()
        .expect("workspace root")
        .join("frontend/e2e/fixtures/real/gradient-1920x1080.tiff");
    assert!(fixture.exists(), "fixture 缺失: {fixture:?}");
    let dir = std::env::temp_dir().join(format!("imgcore-batch-tiff-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("out.png");
    let files = vec![(Uuid::new_v4(), fixture, out.clone())];
    let scheduler = BatchScheduler::new(real_registry());
    let failed = scheduler
        .run(Uuid::new_v4(), Arc::new(exposure_preset()), files.clone())
        .await
        .unwrap();
    assert!(failed.is_empty(), "单文件 TIFF 批处理应成功: {failed:?}");
    assert!(out.exists(), "输出应落盘: {out:?}");
    let (img, _) = scheduler.registry.read(&out).await.unwrap();
    assert_eq!((img.width(), img.height()), (1920, 1080));
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn output_pixels_real_math() {
    // exposure +1EV ≈ ×2（8-bit PNG 量化后仍应在 1e-4 内），证明非 pass-through
    let dir = std::env::temp_dir().join(format!("imgcore-batch-math-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cases = [0.25f32, 0.5f32, 0.75f32];
    let mut files = Vec::new();
    for (i, v) in cases.iter().enumerate() {
        files.push((
            Uuid::new_v4(),
            gray_file(&dir, &format!("g{i}.png"), *v).await,
            dir.join(format!("g{i}_out.png")),
        ));
    }
    let scheduler = BatchScheduler::new(real_registry());
    let preset = Arc::new(exposure_preset());
    let failed = scheduler
        .run(Uuid::new_v4(), preset, files.clone())
        .await
        .unwrap();
    assert!(failed.is_empty(), "{failed:?}");
    for ((_, _, out), v) in files.iter().zip(cases.iter()) {
        let (img, _) = scheduler.registry.read(out).await.unwrap();
        let px = img.pixel(4, 4)[0];
        // 写盘量化后的输入值（trunc(v*255)/255），×2 后 clamp 到 1.0
        let written_in = ((v * 255.0) as u8) as f32 / 255.0;
        let expected = (written_in * 2.0).min(1.0);
        assert!(
            (px - expected).abs() < 1e-4,
            "输入 {v}: 输出 {px} 应 ≈ {expected}（×2 或 clamp）"
        );
        assert!(
            (px - written_in).abs() > 0.1,
            "输出 {px} 与输入 {written_in} 应显著不同（非 pass-through）"
        );
    }
    std::fs::remove_dir_all(&dir).ok();
}

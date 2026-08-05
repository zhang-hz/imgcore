//! T4a 验收：进度序列 / pause-resume / cancel 清理 / 真实输出（数学验证）
//!
//! 测试：
//! 1. `progress_sequence_monotonic` — 逐文件进度事件 done 单调递增至 total，输出真实落盘；
//! 2. `pause_stalls_then_resumes` — 暂停后不启动新文件，恢复后继续完成；
//! 3. `cancel_keeps_completed_cleans_inflight` — 取消：已完成项输出保留
//!    （文档"已完成保留"）、在途项输出清理、run 返回 Ok(cancelled=true)；
//! 4. `output_pixels_real_math` — 0.25/0.5/0.75 灰 → exposure +1EV → 输出 ≈ 2× 输入
//!    （8-bit 量化容差 1e-4），证明非 pass-through。
//!
//! 参数贯通（F13/F23）：并发上限、retry_count/retry_delay_sec、on_error
//! 策略、批次隔离（cancel/written 按批次实例持有）、progress 逐文件状态。
//!
//! 确定性技巧：`sleep_registry()` 用 50ms 慢速 JPEG 模拟 reader（覆盖真实
//! jpeg 槽位）——暂停/取消测试的时序窗口足够大，避免竞态。
use async_trait::async_trait;
use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_dag::persistence::{PersistedGraph, PersistedNode};
use imgcore_io::registry::register_all_builtin;
use imgcore_io::{CodecRegistry, ImageReader, IoResult};
use imgcore_meta::MetaDataBag;
use imgcore_state::batch::BatchProcessParams;
use imgcore_state::Preset;
use imgcore_tasks::BatchScheduler;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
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
    let meta = MetaDataBag::new();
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

// ---------------------------------------------------------------------------
// 慢速 JPEG 模拟 reader：每次读耗时 50ms（暂停/取消时序确定性窗口），
// 返回 8×8 纯灰图；写路径用真实 StdImageWriter（dst 用 .png）。
// ---------------------------------------------------------------------------

struct SleepyJpegReader;

#[async_trait]
impl ImageReader for SleepyJpegReader {
    fn format_name(&self) -> &'static str {
        "jpeg"
    }
    fn can_read(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|s| s.to_str())
            .map(|s| matches!(s, "jpg" | "jpeg"))
            .unwrap_or(false)
    }
    async fn read(&self, _path: &Path, _params: &Value) -> IoResult<(SharedImage, MetaDataBag)> {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let img = ImageF32::new(8, 8, 4, ColorSpaceTag::Srgb).unwrap();
        Ok((Arc::new(img), MetaDataBag::new()))
    }
}

/// 真实 codec + 慢速 jpeg reader（覆盖内置 jpeg 槽位）。
fn sleep_registry() -> Arc<CodecRegistry> {
    let mut registry = CodecRegistry::new();
    register_all_builtin(&mut registry);
    registry.register_reader(Box::new(SleepyJpegReader));
    Arc::new(registry)
}

/// 写一个带 JPEG 魔数的 .jpg 文件（SleepyJpegReader 读取）。
fn sleepy_file(dir: &std::path::Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, b"\xFF\xD8\xFF\xE0\x00\x10JFIF\x00").unwrap();
    path
}

fn default_params() -> BatchProcessParams {
    BatchProcessParams::default()
}

/// 失败不暂停批次的参数（on_error='continue'；默认 'pause' 用于专用测试）。
fn continue_params() -> BatchProcessParams {
    let mut p = BatchProcessParams::default();
    p.on_error = "continue".into();
    p
}

// ---------------------------------------------------------------------------
// 基础验收
// ---------------------------------------------------------------------------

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
    let outcome = scheduler
        .run(Uuid::new_v4(), preset, files.clone(), &continue_params())
        .await
        .unwrap();
    assert!(outcome.failed.is_empty(), "全部文件应成功: {:?}", outcome.failed);
    assert!(!outcome.cancelled);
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
    let outcome = scheduler
        .run(Uuid::new_v4(), Arc::new(exposure_preset()), files.clone(), &continue_params())
        .await
        .unwrap();
    assert!(outcome.failed.is_empty(), "单文件 TIFF 批处理应成功: {:?}", outcome.failed);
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
    let outcome = scheduler
        .run(Uuid::new_v4(), preset, files.clone(), &continue_params())
        .await
        .unwrap();
    assert!(outcome.failed.is_empty(), "{:?}", outcome.failed);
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

// ---------------------------------------------------------------------------
// 暂停 / 取消（确定性：慢速 reader 提供窗口）
// ---------------------------------------------------------------------------

#[tokio::test]
async fn pause_stalls_then_resumes() {
    // 暂停语义：pause 置位后，scheduler 不启动新文件（当前文件完成后停滞）；
    // resume 后继续完成。慢速 reader（50ms/文件）+ 轮询暂停保证确定性：
    // 暂停在首个文件完成前落位，文件 2+ 必然在暂停门等待。
    let dir = std::env::temp_dir().join(format!("imgcore-batch-pause-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files: Vec<_> = (0..4)
        .map(|i| {
            (
                Uuid::new_v4(),
                sleepy_file(&dir, &format!("f{i}.jpg")),
                dir.join(format!("f{i}_out.png")),
            )
        })
        .collect();
    let mut params = default_params();
    params.concurrency = 1;
    let scheduler = BatchScheduler::new(sleep_registry());
    let control = scheduler.clone();
    let preset = Arc::new(exposure_preset());
    let handle = tokio::spawn({
        let s = scheduler.clone();
        let p = Arc::clone(&preset);
        let fs = files.clone();
        async move { s.run(Uuid::new_v4(), p, fs, &params).await }
    });
    // 轮询暂停直到命中（run 激活后 pause 生效；50ms 窗口内必命中）
    let mut paused = false;
    for _ in 0..1000 {
        if control.pause(None) {
            paused = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    assert!(paused, "运行中批次应可暂停");
    assert!(control.is_paused(None));
    tokio::time::sleep(Duration::from_millis(150)).await;
    // 暂停期间：至多首个（在途）文件已写出，后续文件不得启动
    assert!(
        files.iter().skip(1).all(|(_, _, out)| !out.exists()),
        "暂停期间不应启动新文件"
    );
    assert!(control.resume(None));
    let outcome = handle.await.unwrap().unwrap();
    assert!(!outcome.cancelled);
    assert!(outcome.failed.is_empty(), "{:?}", outcome.failed);
    for (_, _, out) in &files {
        assert!(out.exists(), "{out:?} 必须落盘");
    }
    // 批结束后暂停标志随批次实例复位（acceptance 5）
    assert!(!control.is_paused(None));
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn cancel_keeps_completed_cleans_inflight() {
    // 取消语义（"已完成保留"）：取消前已完成项的输出保留；取消后完成
    // （在途）项输出被清理；未启动项无输出。run 返回 Ok(cancelled=true)。
    let dir = std::env::temp_dir().join(format!("imgcore-batch-cancel-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut files = Vec::new();
    for i in 0..16 {
        files.push((
            Uuid::new_v4(),
            sleepy_file(&dir, &format!("f{i}.jpg")),
            dir.join(format!("f{i}_out.png")),
        ));
    }
    let mut params = default_params();
    params.concurrency = 1;
    let scheduler = BatchScheduler::new(sleep_registry());
    let control = scheduler.clone();
    let mut rx = scheduler.progress.subscribe();
    let preset = Arc::new(exposure_preset());
    let handle = tokio::spawn({
        let s = scheduler.clone();
        let p = Arc::clone(&preset);
        let fs = files.clone();
        async move { s.run(Uuid::new_v4(), p, fs, &params).await }
    });
    // 等第一个文件完成（进度事件）再取消：该文件必然在取消前写出 → 保留；
    // 在途文件（已启动未完成）→ 输出清理；未启动 → 无输出。
    let first = rx.recv().await.unwrap();
    assert!(first.done >= 1);
    let first_id = first.current_file.unwrap();
    assert!(control.cancel(Some(first.batch_id)));
    let result = handle.await.unwrap();
    let outcome = result.expect("取消后 run 返回 Ok(outcome.cancelled=true)");
    assert!(outcome.cancelled, "取消应标记 cancelled");
    // 已完成项（取消前写出）输出保留——acceptance 1
    let first_out = files
        .iter()
        .find(|(id, _, _)| *id == first_id)
        .map(|(_, _, out)| out)
        .unwrap();
    assert!(first_out.exists(), "取消前已完成项输出应保留: {first_out:?}");
    // 未启动项无输出（16 个文件、并发 1：取消后绝大部分未启动）
    let started_before_cancel = 1usize;
    let not_started: Vec<_> = files
        .iter()
        .filter(|(id, _, _)| *id != first_id)
        .collect();
    assert!(
        not_started
            .iter()
            .filter(|(_, _, out)| out.exists())
            .count()
            <= started_before_cancel,
        "取消前未完成的项输出应被清理或不存在"
    );
    // 活动批次已释放：written 跟踪清空，无残留状态
    assert!(control.written_paths().is_empty(), "written 跟踪应已清空");
    assert!(!control.is_paused(None));
    // 同一调度器立刻可跑新批次（无共享取消标志残留）
    let again = control
        .run(
            Uuid::new_v4(),
            Arc::new(exposure_preset()),
            vec![(
                Uuid::new_v4(),
                gray_file(&dir, "g.png", 0.25).await,
                dir.join("g_out.png"),
            )],
            &continue_params(),
        )
        .await
        .unwrap();
    assert!(!again.cancelled, "取消后的新批次不应被旧批次残留标志误杀");
    assert!(dir.join("g_out.png").exists());
    std::fs::remove_dir_all(&dir).ok();
}

// ---------------------------------------------------------------------------
// 参数贯通（F13/F23）
// ---------------------------------------------------------------------------

#[tokio::test]
async fn concurrency_limits_parallelism() {
    // 并发上限：concurrency=1 → 串行（4 文件 × 50ms ≈ ≥200ms）；
    // concurrency=4 → 并行（≈ ≤150ms）。时间窗足够宽，避免抖动误判。
    let dir = std::env::temp_dir().join(format!("imgcore-batch-conc-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files: Vec<_> = (0..4)
        .map(|i| {
            (
                Uuid::new_v4(),
                sleepy_file(&dir, &format!("f{i}.jpg")),
                dir.join(format!("f{i}_out.png")),
            )
        })
        .collect();
    let preset = Arc::new(exposure_preset());

    // 串行：单线程池
    let mut serial = default_params();
    serial.concurrency = 1;
    let s1 = BatchScheduler::new(sleep_registry());
    let t0 = std::time::Instant::now();
    let o1 = s1
        .run(Uuid::new_v4(), Arc::clone(&preset), files.clone(), &serial)
        .await
        .unwrap();
    let serial_elapsed = t0.elapsed();
    assert!(o1.failed.is_empty());

    // 并行：4 线程池
    let mut parallel = default_params();
    parallel.concurrency = 4;
    let s4 = BatchScheduler::new(sleep_registry());
    let t1 = std::time::Instant::now();
    let o4 = s4
        .run(Uuid::new_v4(), preset, files, &parallel)
        .await
        .unwrap();
    let parallel_elapsed = t1.elapsed();
    assert!(o4.failed.is_empty());

    assert!(
        serial_elapsed >= Duration::from_millis(150),
        "并发=1 应接近串行（实际 {serial_elapsed:?}）"
    );
    assert!(
        parallel_elapsed < serial_elapsed,
        "并发=4 应显著快于并发=1（串行 {serial_elapsed:?} / 并行 {parallel_elapsed:?}）"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn retry_count_and_delay_apply() {
    // retry_count：失败文件自动重试（on_error='continue'）；
    // 通过日志回调统计 batch_file_retry 事件断言重试次数。
    let dir = std::env::temp_dir().join(format!("imgcore-batch-retry-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let missing = dir.join("missing.jpg"); // 不存在 → 每次尝试都失败
    let files = vec![(Uuid::new_v4(), missing.clone(), dir.join("out.png"))];
    let mut params = default_params();
    params.on_error = "continue".into();
    params.retry_count = 2;
    params.retry_delay_sec = 0; // 测试不等待

    let scheduler = BatchScheduler::new(sleep_registry());
    let retries = Arc::new(Mutex::new(Vec::new()));
    let retries_cb = Arc::clone(&retries);
    scheduler.set_on_log(move |code, fields| {
        if code == "batch_file_retry" {
            retries_cb
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .push(fields.get("attempt").and_then(|v| v.as_u64()).unwrap_or(0));
        }
    });
    let outcome = scheduler
        .run(Uuid::new_v4(), Arc::new(exposure_preset()), files.clone(), &params)
        .await
        .unwrap();
    assert_eq!(outcome.failed.len(), 1, "重试耗尽后仍失败");
    // 首次尝试 + 2 次重试 = 3 次尝试，2 个 retry 事件
    let attempts = retries.lock().unwrap_or_else(|p| p.into_inner()).len();
    assert_eq!(attempts, 2, "retry_count=2 应产生 2 次重试");
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn on_error_skip_disables_retry() {
    // on_error='skip'：失败不重试（即使 retry_count 配置了）
    let dir = std::env::temp_dir().join(format!("imgcore-batch-skip-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let missing = dir.join("missing.jpg");
    let files = vec![(Uuid::new_v4(), missing.clone(), dir.join("out.png"))];
    let mut params = default_params();
    params.on_error = "skip".into();
    params.retry_count = 3;
    params.retry_delay_sec = 0;

    let scheduler = BatchScheduler::new(sleep_registry());
    let retries = Arc::new(Mutex::new(0usize));
    let retries_cb = Arc::clone(&retries);
    scheduler.set_on_log(move |code, _| {
        if code == "batch_file_retry" {
            *retries_cb.lock().unwrap_or_else(|p| p.into_inner()) += 1;
        }
    });
    let outcome = scheduler
        .run(Uuid::new_v4(), Arc::new(exposure_preset()), files, &params)
        .await
        .unwrap();
    assert_eq!(outcome.failed.len(), 1);
    assert_eq!(
        *retries.lock().unwrap_or_else(|p| p.into_inner()),
        0,
        "skip 策略不应重试"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn on_error_pause_stalls_batch() {
    // on_error='pause'：文件最终失败 → 暂停批次（后续文件等待恢复）
    let dir = std::env::temp_dir().join(format!("imgcore-batch-pauserr-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut params = default_params();
    params.concurrency = 1; // 顺序确定性：失败文件之后才轮到有效文件
    params.on_error = "pause".into();
    params.retry_count = 0;
    let files = vec![
        (Uuid::new_v4(), dir.join("missing.jpg"), dir.join("out1.png")),
        (
            Uuid::new_v4(),
            gray_file(&dir, "ok.png", 0.5).await,
            dir.join("out2.png"),
        ),
    ];
    let scheduler = BatchScheduler::new(real_registry());
    let control = scheduler.clone();
    let batch_id = Uuid::new_v4();
    let handle = tokio::spawn({
        let s = scheduler.clone();
        let p = Arc::new(exposure_preset());
        let fs = files.clone();
        async move { s.run(batch_id, p, fs, &params).await }
    });
    // 等批次因失败自动暂停（轮询 is_paused）
    for _ in 0..300 {
        if control.is_paused(Some(batch_id)) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(control.is_paused(Some(batch_id)), "on_error=pause 应暂停批次");
    // 暂停期间有效文件不得写出
    assert!(!dir.join("out2.png").exists(), "暂停期间不应处理后续文件");
    // 恢复后完成
    assert!(control.resume(Some(batch_id)));
    let outcome = handle.await.unwrap().unwrap();
    assert!(!outcome.cancelled);
    assert_eq!(outcome.failed.len(), 1, "缺失文件应失败");
    assert_eq!(outcome.done.len(), 1, "有效文件应完成");
    assert!(dir.join("out2.png").exists());
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn progress_reports_per_file_status() {
    // F13-7：progress 消息携带逐文件状态（file_id → done/failed），
    // batch_status 据此按真实状态标注（并行完成顺序与索引无关）。
    let dir = std::env::temp_dir().join(format!("imgcore-batch-status-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let a = Uuid::new_v4();
    let b = Uuid::new_v4();
    let c = Uuid::new_v4();
    let files = vec![
        (a, gray_file(&dir, "a.png", 0.25).await, dir.join("a_out.png")),
        (b, dir.join("missing.jpg"), dir.join("b_out.png")),
        (c, gray_file(&dir, "c.png", 0.75).await, dir.join("c_out.png")),
    ];
    let scheduler = BatchScheduler::new(real_registry());
    let mut rx = scheduler.progress.subscribe();
    let outcome = scheduler
        .run(Uuid::new_v4(), Arc::new(exposure_preset()), files.clone(), &continue_params())
        .await
        .unwrap();
    assert_eq!(outcome.done.len(), 2);
    assert_eq!(outcome.failed.len(), 1);
    let mut last = None;
    while let Ok(p) = rx.try_recv() {
        last = Some(p);
    }
    let last = last.expect("应有进度消息");
    assert_eq!(last.item_statuses.len(), 3, "逐文件状态应覆盖全部文件");
    let status_of = |fid: Uuid| {
        last.item_statuses
            .iter()
            .find(|s| s.file_id == fid)
            .map(|s| s.status.as_str())
    };
    assert_eq!(status_of(a), Some("done"));
    assert_eq!(status_of(b), Some("failed"));
    assert_eq!(status_of(c), Some("done"));
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn batch_isolation_after_cancel() {
    // F17/F22：批次隔离——批次 A 取消不残留共享取消标志/written 列表；
    // 批次 B 同一调度器正常运行且输出保留。
    let dir = std::env::temp_dir().join(format!("imgcore-batch-iso-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut params = default_params();
    params.concurrency = 1;
    let scheduler = BatchScheduler::new(sleep_registry());
    let control = scheduler.clone();
    let a_files: Vec<_> = (0..4)
        .map(|i| {
            (
                Uuid::new_v4(),
                sleepy_file(&dir, &format!("a{i}.jpg")),
                dir.join(format!("a{i}_out.png")),
            )
        })
        .collect();
    let mut rx = scheduler.progress.subscribe();
    let h_a = tokio::spawn({
        let s = scheduler.clone();
        let p = Arc::new(exposure_preset());
        let fs = a_files.clone();
        async move { s.run(Uuid::new_v4(), p, fs, &params).await }
    });
    let first = rx.recv().await.unwrap();
    assert!(control.cancel(Some(first.batch_id)));
    let outcome_a = h_a.await.unwrap().unwrap();
    assert!(outcome_a.cancelled);
    assert!(control.written_paths().is_empty());

    // 批次 B：正常完成，输出保留（A 的取消清理不得触碰 B 的输出）
    let b_files = vec![(
        Uuid::new_v4(),
        gray_file(&dir, "b.png", 0.5).await,
        dir.join("b_out.png"),
    )];
    let outcome_b = control
        .run(
            Uuid::new_v4(),
            Arc::new(exposure_preset()),
            b_files.clone(),
            &continue_params(),
        )
        .await
        .unwrap();
    assert!(!outcome_b.cancelled, "批次 B 不应被批次 A 的取消残留误杀");
    assert!(outcome_b.failed.is_empty());
    assert!(dir.join("b_out.png").exists(), "批次 B 输出应保留");
    assert!(control.written_paths().is_empty());
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn cancel_wrong_batch_id_does_not_affect_running() {
    // F09：batch_cancel 带错误 batch_id → 不命中，运行中批次不受影响
    let dir = std::env::temp_dir().join(format!("imgcore-batch-cid-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files = vec![(
        Uuid::new_v4(),
        gray_file(&dir, "a.png", 0.25).await,
        dir.join("a_out.png"),
    )];
    let scheduler = BatchScheduler::new(real_registry());
    let control = scheduler.clone();
    let handle = tokio::spawn({
        let s = scheduler.clone();
        let p = Arc::new(exposure_preset());
        let fs = files.clone();
        async move { s.run(Uuid::new_v4(), p, fs, &continue_params()).await }
    });
    tokio::task::yield_now().await;
    assert!(!control.cancel(Some(Uuid::new_v4())));
    let outcome = handle.await.unwrap().unwrap();
    assert!(!outcome.cancelled, "错误 batch_id 不应取消运行中批次");
    assert!(dir.join("a_out.png").exists());
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn internal_error_not_classified_cancelled() {
    // F13-9 结果分类：run 仅对调度层错误返回 Err（并发 run → AlreadyRunning），
    // 取消通过 Ok(outcome.cancelled=true) 表达——不再有"Internal 被归为
    // cancelled"的混淆路径。取消场景见 cancel_keeps_completed_cleans_inflight。
    let registry = Arc::new(CodecRegistry::new());
    let sched = BatchScheduler::new(registry);
    let preset = Arc::new(Preset::new("test", PersistedGraph::default()));
    let empty = vec![];
    let ok = sched
        .run(Uuid::new_v4(), preset, empty, &BatchProcessParams::default())
        .await;
    // 空批次正常完成（Ok，cancelled=false）——取消不再是 Err
    let outcome = ok.expect("空批次应 Ok");
    assert!(!outcome.cancelled);
    assert!(outcome.failed.is_empty());
}

// ---------------------------------------------------------------------------
// 终态/暂停状态事件（F10：batch_progress 载荷真实状态 + 终态消息）
// ---------------------------------------------------------------------------

#[tokio::test]
async fn progress_events_completed_terminal() {
    // F10 回归：run 结束前必须发送 completed 终态消息（含真实 done/success/
    // elapsed，无 ETA）——前端事件状态机据此复位 isRunning（修复前进度消息
    // 只有硬编码 running，批完成无任何消息）。
    let dir = std::env::temp_dir().join(format!("imgcore-batch-term-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut files = Vec::new();
    for i in 0..3 {
        files.push((
            Uuid::new_v4(),
            gray_file(&dir, &format!("g{i}.png"), 0.5).await,
            dir.join(format!("g{i}_out.png")),
        ));
    }
    let scheduler = BatchScheduler::new(real_registry());
    let mut rx = scheduler.progress.subscribe();
    let outcome = scheduler
        .run(
            Uuid::new_v4(),
            Arc::new(exposure_preset()),
            files.clone(),
            &continue_params(),
        )
        .await
        .unwrap();
    assert!(!outcome.cancelled);
    assert!(outcome.failed.is_empty());
    // 收集全部消息：运行中（running，done 单调）→ 终态（completed）
    let mut msgs = vec![];
    loop {
        match rx.try_recv() {
            Ok(p) => msgs.push(p),
            Err(_) => break, // Empty/Lagged/Closed 都结束收集
        }
    }
    let last = msgs.last().expect("批完成应有终态消息");
    assert_eq!(
        last.state,
        imgcore_tasks::BatchProgressState::Completed,
        "终态消息 state 应为 completed"
    );
    assert_eq!(last.done, 3);
    assert_eq!(last.total, 3);
    assert_eq!(last.success, 3);
    assert_eq!(last.failed, 0);
    assert!(last.current_file.is_none(), "终态不应有 current_file");
    assert!(last.eta_ms.is_none(), "终态不应有 ETA");
    assert!(last.elapsed_ms > 0, "终态 elapsed 应为真实耗时");
    assert_eq!(last.item_statuses.len(), 3, "终态逐项状态应完整");
    // 运行中消息：全部 running、done 单调不减、逐项状态逐步填充；
    // ETA 仅当 0 < done < total 时存在（最后一条 done==total 的运行中
    // 消息与外推边界重合，ETA 为 None 属正确行为）。
    for m in &msgs[..msgs.len() - 1] {
        assert_eq!(
            m.state,
            imgcore_tasks::BatchProgressState::Running,
            "运行中消息 state 应为 running"
        );
        if m.done > 0 && m.done < m.total {
            assert!(m.eta_ms.is_some(), "运行中应有线性外推 ETA");
        }
    }
    assert!(
        msgs.windows(2).all(|w| w[0].done <= w[1].done),
        "done 必须单调不减"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn progress_events_cancelled_terminal() {
    // 取消终态消息：state=cancelled（前端据此复位 isRunning 并可按重试渲染）。
    let dir = std::env::temp_dir().join(format!("imgcore-batch-termc-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files: Vec<_> = (0..8)
        .map(|i| {
            (
                Uuid::new_v4(),
                sleepy_file(&dir, &format!("f{i}.jpg")),
                dir.join(format!("f{i}_out.png")),
            )
        })
        .collect();
    let mut params = default_params();
    params.concurrency = 1;
    let scheduler = BatchScheduler::new(sleep_registry());
    let control = scheduler.clone();
    let mut rx = scheduler.progress.subscribe();
    let batch_id = Uuid::new_v4();
    let handle = tokio::spawn({
        let s = scheduler.clone();
        let p = Arc::new(exposure_preset());
        let fs = files.clone();
        async move { s.run(batch_id, p, fs, &params).await }
    });
    // 第一个文件完成后取消
    let first = rx.recv().await.unwrap();
    assert!(first.done >= 1);
    assert!(control.cancel(Some(batch_id)));
    let outcome = handle.await.unwrap().expect("取消后 run 应 Ok");
    assert!(outcome.cancelled);
    // 收集全部消息（含取消后到终态前在途文件的 running 消息）
    let mut msgs = vec![first];
    loop {
        match rx.try_recv() {
            Ok(p) => msgs.push(p),
            Err(_) => break,
        }
    }
    let last = msgs.last().expect("取消应有终态消息");
    assert_eq!(
        last.state,
        imgcore_tasks::BatchProgressState::Cancelled,
        "终态消息 state 应为 cancelled"
    );
    assert_eq!(last.total, 8);
    assert!(last.done < last.total, "取消后 done 应小于 total");
    assert!(last.eta_ms.is_none());
    assert!(last.current_file.is_none());
    // 逐项状态中已完成项标注 done，未启动项不在快照中
    for fs in &last.item_statuses {
        assert_eq!(fs.status, "done");
    }
    assert_eq!(last.item_statuses.len(), last.done);
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn pause_emits_paused_state_event() {
    // 暂停时刻补发 paused 状态事件（修复前无任何 paused 消息——前端
    // isPaused 会被后续 running 事件回滚）。
    let dir = std::env::temp_dir().join(format!("imgcore-batch-pauseev-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files: Vec<_> = (0..4)
        .map(|i| {
            (
                Uuid::new_v4(),
                sleepy_file(&dir, &format!("f{i}.jpg")),
                dir.join(format!("f{i}_out.png")),
            )
        })
        .collect();
    let mut params = default_params();
    params.concurrency = 1;
    let scheduler = BatchScheduler::new(sleep_registry());
    let control = scheduler.clone();
    let mut rx = scheduler.progress.subscribe();
    let preset = Arc::new(exposure_preset());
    let handle = tokio::spawn({
        let s = scheduler.clone();
        let p = Arc::clone(&preset);
        let fs = files.clone();
        async move { s.run(Uuid::new_v4(), p, fs, &params).await }
    });
    // 首个进度事件后暂停（快照已存在 → 补发 paused 消息）
    let first = rx.recv().await.unwrap();
    assert!(control.pause(Some(first.batch_id)));
    // 轮询收集直到出现 paused 消息
    let mut saw_paused = false;
    for _ in 0..500 {
        while let Ok(p) = rx.try_recv() {
            if p.state == imgcore_tasks::BatchProgressState::Paused {
                saw_paused = true;
            }
        }
        if saw_paused {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(saw_paused, "暂停后应收到 paused 状态事件");
    assert!(control.resume(Some(first.batch_id)));
    // 恢复后收到 running 消息
    let mut saw_running = false;
    for _ in 0..500 {
        while let Ok(p) = rx.try_recv() {
            if p.state == imgcore_tasks::BatchProgressState::Running {
                saw_running = true;
            }
        }
        if saw_running {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(saw_running, "恢复后应收到 running 状态事件");
    let outcome = handle.await.unwrap().unwrap();
    assert!(!outcome.cancelled);
    assert!(outcome.failed.is_empty());
    std::fs::remove_dir_all(&dir).ok();
}

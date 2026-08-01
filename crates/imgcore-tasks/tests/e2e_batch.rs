//! E2E batch tests (15 cases) — spec §8.3
//!
//! Each test exercises [`BatchScheduler::run`] through the public API.
//! File-based tests register a minimal mock JPEG codec so the full
//! decode–apply–encode pipeline is exercised without external fixture files.
//! The final test uses the real `sample.jpg` fixture and skips gracefully if
//! it is absent.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::Value;
use tempfile::{tempdir, TempDir};
use uuid::Uuid;

use imgcore_buffer::SharedImage;
use imgcore_dag::persistence::PersistedGraph;
use imgcore_io::{CodecRegistry, ImageReader, ImageWriter, IoResult};
use imgcore_meta::MetaDataBag;
use imgcore_state::Preset;
use imgcore_tasks::{BatchError, BatchScheduler};

// ---------------------------------------------------------------------------
// Mock JPEG codec – no real I/O, returns a 2×2 synthetic image
// ---------------------------------------------------------------------------

struct MockJpegReader;

#[async_trait]
impl ImageReader for MockJpegReader {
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
        let img = imgcore_buffer::ImageF32::new(2, 2, 4, imgcore_buffer::ColorSpaceTag::Srgb)
            .expect("2×2 image is valid");
        Ok((Arc::new(img), MetaDataBag::new()))
    }
}

struct MockJpegWriter;

#[async_trait]
impl ImageWriter for MockJpegWriter {
    fn format_name(&self) -> &'static str {
        "jpeg"
    }

    fn supported_extensions(&self) -> &[&'static str] {
        &["jpg", "jpeg"]
    }

    async fn write(
        &self,
        _path: &Path,
        _image: &SharedImage,
        _meta: &MetaDataBag,
        _params: &Value,
    ) -> IoResult<()> {
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Create a `CodecRegistry` with the mock JPEG reader and writer registered.
fn mock_registry() -> Arc<CodecRegistry> {
    let mut reg = CodecRegistry::new();
    reg.register_reader(Box::new(MockJpegReader));
    reg.register_writer(Box::new(MockJpegWriter));
    Arc::new(reg)
}

/// Create a temp file that looks like a JPEG (just enough magic bytes for
/// `FormatDetector` to recognise it).
fn create_jpeg_tempfile(dir: &TempDir, name: &str) -> PathBuf {
    let path = dir.path().join(name);
    let magic = b"\xFF\xD8\xFF\xE0\x00\x10JFIF\x00";
    std::fs::write(&path, magic).unwrap();
    path
}

/// Build a vector of `(file_id, src, dst)` for `n` mock JPEG files inside
/// `dir`.  Every source file is physically created with JPEG magic bytes.
fn make_file_list(dir: &TempDir, n: usize) -> Vec<(Uuid, PathBuf, PathBuf)> {
    let mut files = Vec::with_capacity(n);
    for i in 0..n {
        let src = create_jpeg_tempfile(dir, &format!("input_{i}.jpg"));
        let dst = dir.path().join(format!("output_{i}.jpg"));
        files.push((Uuid::new_v4(), src, dst));
    }
    files
}

/// Locate the workspace-level `tests/fixtures/` directory.
fn fixtures_dir() -> PathBuf {
    let manifest = PathBuf::from(std::env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .expect("crates/imgcore-tasks")
        .parent()
        .expect("crates")
        .join("tests")
        .join("fixtures")
}

/// Default preset with an empty (no-op) graph.
fn default_preset() -> Arc<Preset> {
    Arc::new(Preset::new("test", PersistedGraph::default()))
}

// ===================================================================
// 1.  Empty paths
// ===================================================================

#[tokio::test]
async fn e2e_batch_empty_paths() {
    let sched = BatchScheduler::new(mock_registry());
    let result = sched.run(Uuid::new_v4(), default_preset(), vec![]).await;
    assert!(result.is_ok(), "empty path list should succeed");
}

// ===================================================================
// 2.  Empty preset (default / empty graph)
// ===================================================================

#[tokio::test]
async fn e2e_batch_empty_preset() {
    let sched = BatchScheduler::new(mock_registry());
    let dir = tempdir().unwrap();
    let files = make_file_list(&dir, 3);
    let result = sched.run(Uuid::new_v4(), default_preset(), files).await;
    assert!(
        result.is_ok(),
        "empty preset should not block batch execution"
    );
}

// ===================================================================
// 3.  Single file – success
// ===================================================================

#[tokio::test]
async fn e2e_batch_single_file_success() {
    let sched = BatchScheduler::new(mock_registry());
    let dir = tempdir().unwrap();
    let files = make_file_list(&dir, 1);
    let result = sched.run(Uuid::new_v4(), default_preset(), files).await;
    assert!(result.is_ok(), "single file batch should succeed");
}

// ===================================================================
// 4.  Single file – source not found on disk
// ===================================================================

#[tokio::test]
async fn e2e_batch_single_file_not_found() {
    let sched = BatchScheduler::new(mock_registry());
    let dir = tempdir().unwrap();
    // Source path does **not** exist on disk – FormatDetector will fail.
    let src = dir.path().join("nonexistent.jpg");
    let dst = dir.path().join("out.jpg");
    let files = vec![(Uuid::new_v4(), src, dst)];
    let result = sched.run(Uuid::new_v4(), default_preset(), files).await;
    assert!(
        result.is_ok(),
        "file-not-found error should be isolated and not propagate"
    );
}

// ===================================================================
// 5.  Multiple files – all succeed
// ===================================================================

#[tokio::test]
async fn e2e_batch_multiple_files_success() {
    let sched = BatchScheduler::new(mock_registry());
    let dir = tempdir().unwrap();
    let files = make_file_list(&dir, 5);
    let result = sched.run(Uuid::new_v4(), default_preset(), files).await;
    assert!(result.is_ok(), "batch with 5 valid files should succeed");
}

// ===================================================================
// 6.  Mixed success and failure
// ===================================================================

#[tokio::test]
async fn e2e_batch_mixed_success_failure() {
    let sched = BatchScheduler::new(mock_registry());
    let dir = tempdir().unwrap();
    let mut files = make_file_list(&dir, 3); // 3 valid
                                             // Append 2 entries whose source does **not** exist
    for i in 0..2 {
        let src = dir.path().join(format!("missing_{i}.jpg"));
        let dst = dir.path().join(format!("out_missing_{i}.jpg"));
        files.push((Uuid::new_v4(), src, dst));
    }
    let result = sched.run(Uuid::new_v4(), default_preset(), files).await;
    assert!(
        result.is_ok(),
        "mixed success/failure should still return Ok (errors isolated)"
    );
}

// ===================================================================
// 7.  All files fail
// ===================================================================

#[tokio::test]
async fn e2e_batch_all_files_fail() {
    let sched = BatchScheduler::new(mock_registry());
    let dir = tempdir().unwrap();
    let files: Vec<_> = (0..5)
        .map(|i| {
            let src = dir.path().join(format!("missing_{i}.jpg"));
            let dst = dir.path().join(format!("out_{i}.jpg"));
            (Uuid::new_v4(), src, dst)
        })
        .collect();
    let result = sched.run(Uuid::new_v4(), default_preset(), files).await;
    assert!(
        result.is_ok(),
        "all-fail batch should still return Ok (errors are isolated per-file)"
    );
}

// ===================================================================
// 8.  Scheduler reuse – run twice on the same scheduler
// ===================================================================

#[tokio::test]
async fn e2e_batch_scheduler_reuse() {
    let sched = BatchScheduler::new(mock_registry());
    let dir = tempdir().unwrap();

    let batch1 = make_file_list(&dir, 3);
    let r1 = sched.run(Uuid::new_v4(), default_preset(), batch1).await;
    assert!(r1.is_ok(), "first run should succeed");

    let batch2 = make_file_list(&dir, 2);
    let r2 = sched.run(Uuid::new_v4(), default_preset(), batch2).await;
    assert!(
        r2.is_ok(),
        "second run on same scheduler should also succeed"
    );
}

// ===================================================================
// 9.  Duplicate file IDs in a single batch
// ===================================================================

#[tokio::test]
async fn e2e_batch_duplicate_file_ids() {
    let sched = BatchScheduler::new(mock_registry());
    let dir = tempdir().unwrap();
    let dup_id = Uuid::new_v4();

    let a_src = create_jpeg_tempfile(&dir, "a.jpg");
    let a_dst = dir.path().join("out_a.jpg");
    let b_src = create_jpeg_tempfile(&dir, "b.jpg");
    let b_dst = dir.path().join("out_b.jpg");

    let files = vec![(dup_id, a_src, a_dst), (dup_id, b_src, b_dst)];
    let result = sched.run(Uuid::new_v4(), default_preset(), files).await;
    assert!(
        result.is_ok(),
        "duplicate file IDs should not cause a scheduler-level error"
    );
}

// ===================================================================
// 10.  Cancel before run
// ===================================================================

#[tokio::test]
async fn e2e_batch_cancel_before_run() {
    let sched = BatchScheduler::new(mock_registry());
    let dir = tempdir().unwrap();
    let files = make_file_list(&dir, 5);

    sched.cancel();
    assert!(sched.cancel.is_cancelled());

    let result = sched.run(Uuid::new_v4(), default_preset(), files).await;
    assert!(
        matches!(result, Err(BatchError::Cancelled)),
        "cancelled batch should return Err(BatchError::Cancelled)"
    );
    // 一次性 token 契约：run 取消返回前自动 reset，后续批次不受影响
    // （修复前 token 保持已取消，所有后续批次立即失败直至应用重启）。
    assert!(
        !sched.cancel.is_cancelled(),
        "run() should reset the cancel token after a cancelled batch"
    );
}

// ===================================================================
// 11.  Cancel during run
// ===================================================================

#[tokio::test]
async fn e2e_batch_cancel_during_run() {
    let sched = BatchScheduler::new(mock_registry());
    let dir = tempdir().unwrap();
    let files = make_file_list(&dir, 100);

    // Clone the cancel token so we can cancel after moving `sched` into the task.
    let cancel_token = sched.cancel.clone();

    let handle = tokio::spawn({
        let preset = default_preset();
        async move { sched.run(Uuid::new_v4(), preset, files).await }
    });

    // Yield once so the spawned task may start before we cancel.
    tokio::task::yield_now().await;
    cancel_token.cancel();

    let result = handle.await.unwrap();
    assert!(
        matches!(result, Err(BatchError::Cancelled)),
        "cancelled batch should return Err(BatchError::Cancelled)"
    );
    // 一次性 token 契约：run 取消返回前自动 reset（见 e2e_batch_cancel_before_run 注释）。
    assert!(
        !cancel_token.is_cancelled(),
        "run() should reset the cancel token after a cancelled batch"
    );
}

// ===================================================================
// 12.  Cancel, reset, then re-run
// ===================================================================

#[tokio::test]
async fn e2e_batch_cancel_reset_and_rerun() {
    let sched = BatchScheduler::new(mock_registry());
    let dir = tempdir().unwrap();
    let files = make_file_list(&dir, 3);

    // Cancel, verify, reset, verify reset.
    sched.cancel();
    assert!(sched.cancel.is_cancelled());
    sched.cancel.reset();
    assert!(!sched.cancel.is_cancelled(), "token should be reset");

    // Run after reset – should process normally.
    let result = sched.run(Uuid::new_v4(), default_preset(), files).await;
    assert!(result.is_ok(), "run after reset should succeed");
    assert!(
        !sched.cancel.is_cancelled(),
        "run should not set the cancel flag"
    );
}

// ===================================================================
// 13.  Large batch (100 files)
// ===================================================================

#[tokio::test]
async fn e2e_batch_large_batch() {
    let sched = BatchScheduler::new(mock_registry());
    let dir = tempdir().unwrap();
    let files = make_file_list(&dir, 100);

    let result = sched.run(Uuid::new_v4(), default_preset(), files).await;
    assert!(result.is_ok(), "large batch (100 files) should succeed");
}

// ===================================================================
// 14.  Concurrent schedulers
// ===================================================================

#[tokio::test]
async fn e2e_batch_concurrent_schedulers() {
    let sched_a = BatchScheduler::new(mock_registry());
    let sched_b = BatchScheduler::new(mock_registry());
    let dir = tempdir().unwrap();

    let files_a = make_file_list(&dir, 5);
    let files_b = make_file_list(&dir, 5);

    let h_a =
        tokio::spawn(async move { sched_a.run(Uuid::new_v4(), default_preset(), files_a).await });
    let h_b =
        tokio::spawn(async move { sched_b.run(Uuid::new_v4(), default_preset(), files_b).await });

    let r_a = h_a.await.unwrap();
    let r_b = h_b.await.unwrap();
    assert!(r_a.is_ok(), "concurrent scheduler A should succeed");
    assert!(r_b.is_ok(), "concurrent scheduler B should succeed");
}

// ===================================================================
// 15.  Real JPEG fixture (graceful skip if sample.jpg is missing)
// ===================================================================

#[tokio::test]
async fn e2e_batch_with_fixture() {
    let fixture_path = fixtures_dir().join("sample.jpg");
    if !fixture_path.exists() {
        eprintln!("skip: sample.jpg fixture not found");
        return;
    }

    // Wrap real codecs under the format names that CodecRegistry dispatches on.
    use imgcore_io::readers::standard::StdImageReader;
    use imgcore_io::writers::standard::StdImageWriter;

    struct JpegReader(StdImageReader);

    #[async_trait]
    impl ImageReader for JpegReader {
        fn format_name(&self) -> &'static str {
            "jpeg"
        }
        fn can_read(&self, path: &Path) -> bool {
            self.0.can_read(path)
        }
        async fn read(&self, path: &Path, params: &Value) -> IoResult<(SharedImage, MetaDataBag)> {
            self.0.read(path, params).await
        }
    }

    struct JpegWriter(StdImageWriter);

    #[async_trait]
    impl ImageWriter for JpegWriter {
        fn format_name(&self) -> &'static str {
            "jpeg"
        }
        fn supported_extensions(&self) -> &[&'static str] {
            &["jpg", "jpeg"]
        }
        async fn write(
            &self,
            path: &Path,
            image: &SharedImage,
            meta: &MetaDataBag,
            params: &Value,
        ) -> IoResult<()> {
            self.0.write(path, image, meta, params).await
        }
    }

    let mut reg = CodecRegistry::new();
    reg.register_reader(Box::new(JpegReader(StdImageReader)));
    reg.register_writer(Box::new(JpegWriter(StdImageWriter)));
    let registry = Arc::new(reg);

    let sched = BatchScheduler::new(registry);
    let dir = tempdir().unwrap();
    let dst = dir.path().join("output.jpg");

    let files = vec![(Uuid::new_v4(), fixture_path, dst)];
    let result = sched.run(Uuid::new_v4(), default_preset(), files).await;
    assert!(
        result.is_ok(),
        "batch with real JPEG fixture should succeed"
    );
}

use imgcore_io::CodecRegistry;
use imgcore_tasks::{BatchError, BatchScheduler};
use std::sync::Arc;

#[tokio::test]
async fn test_batch_scheduler_creation() {
    let registry = Arc::new(CodecRegistry::new());
    let _sched = BatchScheduler::new(registry);
}

#[tokio::test]
async fn test_batch_cancel_no_active_batch_is_noop() {
    // 取消/暂停/恢复按批次寻址：无运行批次时返回 false（不命中），
    // 不残留任何标志——下一次 run 不受影响。
    let registry = Arc::new(CodecRegistry::new());
    let sched = BatchScheduler::new(registry);
    assert!(!sched.cancel(None));
    assert!(!sched.pause(None));
    assert!(!sched.resume(None));
    assert!(!sched.is_paused(None));
}

#[test]
fn test_error_display() {
    let e = BatchError::PresetNotFound(uuid::Uuid::new_v4());
    let s = format!("{e}");
    assert!(s.contains("preset not found"));
}

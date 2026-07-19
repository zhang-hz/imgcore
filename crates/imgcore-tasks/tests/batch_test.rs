#![allow(unused_imports, unused_variables, dead_code)]
use imgcore_io::CodecRegistry;
use imgcore_tasks::{BatchError, BatchScheduler, CancelToken};
use std::sync::Arc;

#[tokio::test]
async fn test_batch_scheduler_creation() {
    let registry = Arc::new(CodecRegistry::new());
    let _sched = BatchScheduler::new(registry);
}

#[tokio::test]
async fn test_batch_cancel() {
    let registry = Arc::new(CodecRegistry::new());
    let sched = BatchScheduler::new(registry);
    sched.cancel();
    assert!(sched.cancel.is_cancelled());
}

#[test]
fn test_error_display() {
    let e = BatchError::PresetNotFound(uuid::Uuid::new_v4());
    let s = format!("{e}");
    assert!(s.contains("preset not found"));
}

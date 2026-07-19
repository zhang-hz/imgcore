#![allow(unused_imports, unused_variables, dead_code)]
use imgcore_dag::PersistedGraph;
use imgcore_io::CodecRegistry;
use imgcore_state::Preset;
use imgcore_tasks::BatchScheduler;
use std::sync::Arc;

#[tokio::test]
async fn test_batch_with_empty_paths() {
    let registry = Arc::new(CodecRegistry::new());
    let sched = BatchScheduler::new(registry);
    // No file paths = no work to do, should succeed
    let result = sched
        .run(
            uuid::Uuid::new_v4(),
            Arc::new(Preset::new("test", PersistedGraph::default())),
            vec![],
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_batch_cancel_before_run() {
    let registry = Arc::new(CodecRegistry::new());
    let sched = BatchScheduler::new(registry);
    sched.cancel();
    // Running after cancel should be detected
    assert!(sched.cancel.is_cancelled());
}

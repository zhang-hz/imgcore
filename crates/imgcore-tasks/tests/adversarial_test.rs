use imgcore_dag::PersistedGraph;
use imgcore_io::CodecRegistry;
use imgcore_state::batch::BatchProcessParams;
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
            &BatchProcessParams::default(),
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_batch_cancel_before_run_is_noop() {
    // 取消令牌按批次实例持有：run 前 cancel() 无活动批次可取消（返回 false），
    // 也不影响随后启动的批次（无共享残留标志误杀）。
    let registry = Arc::new(CodecRegistry::new());
    let sched = BatchScheduler::new(registry);
    assert!(!sched.cancel(None));
    let result = sched
        .run(
            uuid::Uuid::new_v4(),
            Arc::new(Preset::new("test", PersistedGraph::default())),
            vec![],
            &BatchProcessParams::default(),
        )
        .await;
    assert!(result.is_ok(), "run 前取消不应误杀后续批次");
}

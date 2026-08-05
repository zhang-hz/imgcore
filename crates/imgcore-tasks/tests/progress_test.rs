use imgcore_tasks::{BatchProgress, BatchProgressState, GroupManager, ProgressChannel};
use uuid::Uuid;

#[tokio::test]
async fn test_progress_channel() {
    let ch = ProgressChannel::new(16);
    let mut rx = ch.subscribe();
    let id = Uuid::new_v4();
    ch.send(BatchProgress {
        batch_id: id,
        state: BatchProgressState::Running,
        done: 1,
        total: 10,
        current_file: None,
        success: 1,
        failed: 0,
        item_statuses: vec![],
        elapsed_ms: 5,
        eta_ms: None,
    });
    let p = rx.recv().await.unwrap();
    assert_eq!(p.done, 1);
    assert_eq!(p.total, 10);
    assert_eq!(p.state, BatchProgressState::Running);
}

#[test]
fn test_progress_state_as_str() {
    // 事件载荷字符串值（前端状态联合契约）
    assert_eq!(BatchProgressState::Running.as_str(), "running");
    assert_eq!(BatchProgressState::Paused.as_str(), "paused");
    assert_eq!(BatchProgressState::Completed.as_str(), "completed");
    assert_eq!(BatchProgressState::Cancelled.as_str(), "cancelled");
}

#[test]
fn test_group_manager() {
    let mut gm = GroupManager::new();
    let id = gm.create("Test", vec![Uuid::new_v4(), Uuid::new_v4()]);
    assert!(gm.get(id).is_some());
    assert_eq!(gm.list().len(), 1);
}

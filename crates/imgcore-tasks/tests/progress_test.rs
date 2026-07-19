#![allow(unused_imports, unused_variables, dead_code)]
use imgcore_tasks::{BatchProgress, GroupManager, ProgressChannel};
use uuid::Uuid;

#[tokio::test]
async fn test_progress_channel() {
    let ch = ProgressChannel::new(16);
    let mut rx = ch.subscribe();
    let id = Uuid::new_v4();
    ch.send(BatchProgress {
        batch_id: id,
        done: 1,
        total: 10,
        current_file: None,
        success: 1,
        failed: 0,
    });
    let p = rx.recv().await.unwrap();
    assert_eq!(p.done, 1);
    assert_eq!(p.total, 10);
}

#[test]
fn test_group_manager() {
    let mut gm = GroupManager::new();
    let id = gm.create("Test", vec![Uuid::new_v4(), Uuid::new_v4()]);
    assert!(gm.get(id).is_some());
    assert_eq!(gm.list().len(), 1);
}

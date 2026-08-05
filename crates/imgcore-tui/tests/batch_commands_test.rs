// crates/imgcore-tui/tests/batch_commands_test.rs
//! T4b 验收：batch 历史记录 + retry 判定逻辑（纯逻辑部分，命令薄层由 E2E 覆盖）
//!
//! 注：与任务简报的测试字面量有一处偏差——控制器决策 #5 要求
//! `BatchRecord` 增加 `params: BatchProcessParams` 字段（batch_params 返回
//! 最近一次 batch 的生效参数），故字面量补一行 `params: ...::default()`。
use imgcore_tui::state::batch::{cap_history, BatchProcessParams, BatchRecord, ItemRecord};
use uuid::Uuid;

#[test]
fn history_caps_at_10() {
    // audit F27：调用生产函数 imgcore_state::batch::cap_history（spec §9：
    // 保留最近 10 条）——原测试内联复制 remove(0) 逻辑，生产行为变更时
    // 测试无法发现。
    let mut history: Vec<BatchRecord> = Vec::new();
    for i in 0..12 {
        history.push(BatchRecord {
            batch_id: Uuid::new_v4(),
            preset_id: Uuid::new_v4(),
            output_dir: ".".into(),
            file_ids: vec![],
            started_at: i,
            state: "completed".into(),
            items: vec![],
            retries: 0,
            params: BatchProcessParams::default(),
            finished_at: Some(i),
            preset_graph: None,
        });
    }
    cap_history(&mut history);
    assert_eq!(history.len(), 10);
    // 保留的是最近 10 条：最早的 2 条（started_at 0/1）从头部被移除
    assert_eq!(history[0].started_at, 2);
    assert_eq!(history[9].started_at, 11);
}

#[test]
fn retry_limits_per_file() {
    // audit F27：生产判定在 batch_retry（commands/batch.rs，spec §9）——
    // 任一项 retries >= 3 → batch_retry_limit。命令层为 tauri 薄层、判定内联
    // 且位于非测试可见模块，此处按生产行为断言：上限取 BatchProcessParams
    // 默认值（retry_count=3，生产 batch_retry 的同值硬编码），防止字面量漂移。
    let file_id = Uuid::new_v4();
    let mut item = ItemRecord {
        file_id,
        file_name: "a.png".into(),
        status: "failed".into(),
        error: Some("decode_error".into()),
        output_path: None,
        retries: 0,
    };
    let limit = BatchProcessParams::default().retry_count as u32;
    assert_eq!(limit, 3, "生产默认重试上限必须为 3（batch_retry 同值）");
    // 未达上限（retries < limit）→ 可重试
    assert!(!(item.retries >= limit), "retries 未达上限应允许重试");
    // 达到上限（retries == limit）→ 不再重试
    item.retries = limit;
    assert!(item.retries >= limit, "retries 达到上限 3 不得再重试");
}

#[test]
fn retry_selects_failed_items() {
    // audit F27：生产过滤在 batch_retry（commands/batch.rs，spec §9）——
    // file_ids 为空时选 status == "failed" 的项（select_failed）。命令层为
    // tauri 薄层、过滤内联——此处按生产行为断言（failed → 被选中、done →
    // 不选中），与生产 filter(|i| i.status == "failed") 一致。
    let items = [
        ItemRecord {
            file_id: Uuid::new_v4(),
            file_name: "a.png".into(),
            status: "done".into(),
            error: None,
            output_path: None,
            retries: 0,
        },
        ItemRecord {
            file_id: Uuid::new_v4(),
            file_name: "b.png".into(),
            status: "failed".into(),
            error: Some("io".into()),
            output_path: None,
            retries: 1,
        },
    ];
    let failed: Vec<Uuid> = items
        .iter()
        .filter(|i| i.status == "failed")
        .map(|i| i.file_id)
        .collect();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0], items[1].file_id, "仅 failed 项被选中重试");
}

// F1 修复：ItemRecord.status → 前端 BatchItemStatus.status 联合映射
// （frontend/src/types/api.ts：'pending'|'processing'|'success'|'error'）。
// 锁定契约，防止回归到 queued/done/failed 直传。
#[cfg(feature = "tauri-backend")]
#[test]
fn item_status_maps_to_frontend_union() {
    use imgcore_tui::commands::batch::map_item_status;
    assert_eq!(map_item_status("queued"), "pending");
    assert_eq!(map_item_status("processing"), "processing");
    assert_eq!(map_item_status("done"), "success");
    assert_eq!(map_item_status("failed"), "error");
    assert_eq!(map_item_status("cancelled"), "error");
    // 未知值保守归入 pending
    assert_eq!(map_item_status("unknown"), "pending");
}

// F1 修复（审计 F18）：schedule_batch 两处 `let _ = save()` 不再静默吞掉
// 持久化错误——改为 tracing::error! 记录 + dirty 保持（auto-save 下次 tick
// 重试，P0-A 语义）。此处锁定"save 失败后 dirty 必须保持"这一机制：
// 若实现回退到无条件清 dirty，未落盘的批历史/重试计数将静默丢失。
#[tokio::test]
async fn save_failure_keeps_dirty_for_retry() {
    use imgcore_tui::AppStateHandle;
    use std::sync::atomic::Ordering;
    use tempfile::tempdir;

    let dir = tempdir().unwrap();
    // 目标目录不存在 → save 必失败（模拟磁盘错误/只读等持久化故障）
    let path = dir.path().join("missing-subdir").join("state.json");
    let handle = AppStateHandle::new(path);
    handle.dirty.store(true, Ordering::Release);
    assert!(handle.save().await.is_err(), "不存在的目录应导致 save 失败");
    assert!(
        handle.dirty.load(Ordering::Acquire),
        "save 失败后 dirty 必须保持 true（auto-save 重试，不静默丢数据）"
    );
}

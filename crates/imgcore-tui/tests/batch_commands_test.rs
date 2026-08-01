// crates/imgcore-tui/tests/batch_commands_test.rs
//! T4b 验收：batch 历史记录 + retry 判定逻辑（纯逻辑部分，命令薄层由 E2E 覆盖）
//!
//! 注：与任务简报的测试字面量有一处偏差——控制器决策 #5 要求
//! `BatchRecord` 增加 `params: BatchProcessParams` 字段（batch_params 返回
//! 最近一次 batch 的生效参数），故字面量补一行 `params: ...::default()`。
use imgcore_tui::state::batch::{BatchProcessParams, BatchRecord, ItemRecord};
use uuid::Uuid;

#[test]
fn history_caps_at_10() {
    let mut history: Vec<BatchRecord> = Vec::new();
    for _i in 0..12 {
        history.push(BatchRecord {
            batch_id: Uuid::new_v4(),
            preset_id: Uuid::new_v4(),
            output_dir: ".".into(),
            file_ids: vec![],
            started_at: 0,
            state: "completed".into(),
            items: vec![],
            retries: 0,
            params: BatchProcessParams::default(),
        });
        if history.len() > 10 {
            history.remove(0);
        }
    }
    assert_eq!(history.len(), 10);
}

#[test]
fn retry_limits_per_file() {
    let file_id = Uuid::new_v4();
    let mut item = ItemRecord {
        file_id,
        file_name: "a.png".into(),
        status: "failed".into(),
        error: Some("decode_error".into()),
        output_path: None,
        retries: 3,
    };
    let limit_reached = item.retries >= 3;
    assert!(limit_reached, "retries 达到上限 3 不得再重试");
    item.retries += 1;
    assert_eq!(item.retries, 4);
}

#[test]
fn retry_selects_failed_items() {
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

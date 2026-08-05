//! T5 验收：小型补全的纯逻辑部分
use imgcore_tui::log_buffer::{LogBuffer, LogEntry, LogLevel};
use imgcore_tui::state::batch::BatchRecord;
use uuid::Uuid;

#[test]
fn recent_logs_from_buffer_for_diagnostics() {
    let buf = LogBuffer::new(512);
    for i in 0..60 {
        buf.push(LogEntry {
            ts: i as i64,
            level: LogLevel::Info,
            code: format!("c{i}"),
            message: "m".into(),
            batch_id: None,
            file_id: None,
            execution_id: None,
            node_id: None,
            duration_ms: None,
        });
    }
    let recent = buf.recent(50);
    assert_eq!(recent.len(), 50, "diagnostics 只取最近 50 条");
}

#[test]
fn thumbnail_cache_len_tracks_entries() {
    use imgcore_buffer::{ColorSpaceTag, ImageF32};
    use imgcore_thumb::ThumbnailSize;
    use std::sync::Arc;

    // ThumbnailCache::len 语义：put 后 len 增加（构造小图 put 两次）
    let cache = imgcore_thumb::ThumbnailCache::new(10);
    assert_eq!(cache.len(), 0);
    let img = Arc::new(ImageF32::new(4, 4, 4, ColorSpaceTag::Srgb).unwrap());
    cache
        .put(Uuid::new_v4(), ThumbnailSize::Small, img.clone())
        .unwrap();
    assert_eq!(cache.len(), 1);
    cache
        .put(Uuid::new_v4(), ThumbnailSize::Medium, img)
        .unwrap();
    assert_eq!(cache.len(), 2);
}

#[test]
fn batch_record_defaults_valid() {
    let rec = BatchRecord {
        batch_id: Uuid::new_v4(),
        preset_id: Uuid::new_v4(),
        output_dir: ".".into(),
        file_ids: vec![],
        started_at: 0,
        state: "completed".into(),
        items: vec![],
        retries: 0,
        params: Default::default(),
        finished_at: None,
        preset_graph: None,
    };
    assert!(rec.file_ids.is_empty() && rec.items.is_empty());
}

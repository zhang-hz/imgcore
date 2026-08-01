// crates/imgcore-tui/tests/log_buffer_test.rs
//! T3a 验收：日志环行为
use std::sync::Arc;

use imgcore_tui::log_buffer::{with_log_bridge, LogBuffer, LogEntry, LogLevel};
use tracing_subscriber::prelude::*;
use uuid::Uuid;

fn entry(seq_marker: &str) -> LogEntry {
    LogEntry {
        ts: 1_000,
        level: LogLevel::Info,
        code: format!("code_{seq_marker}"),
        message: format!("msg_{seq_marker}"),
        batch_id: None,
        file_id: None,
        execution_id: None,
        node_id: None,
        duration_ms: None,
    }
}

#[test]
fn push_recent_is_time_descending() {
    let buf = LogBuffer::new(512);
    buf.push(entry("a"));
    buf.push(entry("b"));
    let recent = buf.recent(10);
    assert_eq!(recent.len(), 2);
    assert_eq!(recent[0].code, "code_b", "recent 必须时间倒序（后进先出）");
    assert_eq!(recent[1].code, "code_a");
}

#[test]
fn capacity_truncates_oldest() {
    let buf = LogBuffer::new(4);
    for i in 0..6 {
        buf.push(entry(&i.to_string()));
    }
    assert_eq!(buf.snapshot().len(), 4);
    assert!(
        !buf.snapshot().iter().any(|e| e.code == "code_0"),
        "最旧条目必须被截断"
    );
}

#[test]
fn by_execution_filters() {
    let buf = LogBuffer::new(512);
    let ex = Uuid::new_v4();
    let mut e = entry("x");
    e.execution_id = Some(ex);
    buf.push(e);
    buf.push(entry("y"));
    let filtered = buf.by_execution(ex, 10);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].code, "code_x");
}

#[test]
fn drain_since_incremental() {
    let buf = LogBuffer::new(512);
    buf.push(entry("a"));
    let seq = buf.last_seq();
    buf.push(entry("b"));
    let drained = buf.drain_since(seq);
    assert_eq!(drained.len(), 1);
    assert_eq!(drained[0].1.code, "code_b");
}

#[test]
fn has_code_detects() {
    let buf = LogBuffer::new(512);
    buf.push(entry("a"));
    assert!(buf.has_code("code_a"));
    assert!(!buf.has_code("code_missing"));
}

#[test]
fn serde_serializes_camel_case() {
    let buf = LogBuffer::new(512);
    buf.push(entry("a"));
    let json = serde_json::to_string(&buf.snapshot()[0]).unwrap();
    assert!(
        json.contains("execution_id"),
        "字段名保持 snake_case（前端契约）"
    );
}

/// tracing 事件 → FieldExtractor → 日志环条目 的端到端契约。
///
/// 每次测试用独立 registry + `set_default`（返回 guard）安装 subscriber，
/// guard 在测试结束时 drop，避免全局 subscriber 泄漏到其他测试。
#[test]
fn log_bridge_layer_end_to_end() {
    let buffer: Arc<LogBuffer> = Arc::new(LogBuffer::new(512));
    let subscriber = tracing_subscriber::registry().with(with_log_bridge(Arc::clone(&buffer)));
    let guard = tracing::subscriber::set_default(subscriber);

    let uuid = Uuid::new_v4();
    tracing::info!(
        code = "decode_done",
        library = "image/jpeg",
        format = "jpeg",
        width = 1920,
        height = 1080,
        duration_ms = 42,
        execution_id = %uuid,
        "decoded jpeg"
    );
    tracing::warn!(code = "op_warn", "something suspicious");
    tracing::info!("bare event without code");

    // 事件同步落盘，先摘除 subscriber 再断言
    drop(guard);

    let entries = buffer.snapshot();
    assert_eq!(entries.len(), 3);

    let done = entries
        .iter()
        .find(|e| e.code == "decode_done")
        .expect("decode_done 事件必须落盘");
    assert_eq!(done.level, LogLevel::Info, "info 事件映射为 Info 级别");
    assert_eq!(done.message, "decoded jpeg", "消息字段必须被提取");
    assert_eq!(done.duration_ms, Some(42), "duration_ms 数值字段必须被提取");
    assert_eq!(
        done.execution_id,
        Some(uuid),
        "execution_id 必须解析为 Uuid"
    );

    let warn = entries
        .iter()
        .find(|e| e.code == "op_warn")
        .expect("warn 事件必须落盘");
    assert_eq!(warn.level, LogLevel::Warn, "warn 事件映射为 Warn 级别");

    let bare = entries
        .iter()
        .find(|e| e.message == "bare event without code")
        .expect("bare 事件必须落盘");
    assert_eq!(bare.code, "event", "无 code 字段的事件默认 code 为 event");
}

// crates/imgcore-tui/tests/log_buffer_test.rs
//! T3a 验收：日志环行为
use imgcore_tui::log_buffer::{LogBuffer, LogEntry, LogLevel};
use uuid::Uuid;

fn entry(seq_marker: &str) -> LogEntry {
    LogEntry {
        ts: 1_000, level: LogLevel::Info, code: format!("code_{seq_marker}"),
        message: format!("msg_{seq_marker}"), batch_id: None, file_id: None,
        execution_id: None, node_id: None, duration_ms: None,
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
    for i in 0..6 { buf.push(entry(&i.to_string())); }
    assert_eq!(buf.snapshot().len(), 4);
    assert!(!buf.snapshot().iter().any(|e| e.code == "code_0"), "最旧条目必须被截断");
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
    assert!(json.contains("execution_id"), "字段名保持 snake_case（前端契约）");
}

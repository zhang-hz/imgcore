//! 后端日志环：容量固定 RingBuffer + tracing Layer 桥接。
//!
//! tracing 事件（库层证据点：decode_done/encode_done/op_process 等）通过
//! [`LogBridgeLayer`] 落盘到 [`LogBuffer`]；前端桥接任务
//! [`spawn_log_bridge`] 每 200ms 增量读取（`drain_since`）并作为
//! `app_event`（`kind: "log_entry"`）推送到前端。
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tracing::{field::Visit, Event, Subscriber};
use tracing_subscriber::Layer;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Info,
    Success,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct LogEntry {
    pub ts: i64,
    pub level: LogLevel,
    pub code: String,
    pub message: String,
    pub batch_id: Option<Uuid>,
    pub file_id: Option<Uuid>,
    pub execution_id: Option<Uuid>,
    pub node_id: Option<Uuid>,
    pub duration_ms: Option<u64>,
}

/// 容量固定的日志环。内部以 `(seq, entry)` 顺序存储（seq 单调递增），
/// 所有查询视图（recent/snapshot/by_execution）均由同一存储派生，
/// `drain_since` 按 seq 增量返回（桥接任务轮询依据）。
pub struct LogBuffer {
    inner: Mutex<VecDeque<(u64, LogEntry)>>,
    capacity: usize,
    seq: AtomicU64,
}

impl LogBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            inner: Mutex::new(VecDeque::with_capacity(capacity)),
            capacity,
            seq: AtomicU64::new(0),
        }
    }
    /// 追加条目；返回递增序号（桥接任务增量读取依据）。容量满时丢弃最旧。
    pub fn push(&self, entry: LogEntry) -> u64 {
        let seq = self.seq.fetch_add(1, Ordering::Relaxed) + 1;
        let mut inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        if inner.len() >= self.capacity {
            inner.pop_front();
        }
        inner.push_back((seq, entry));
        seq
    }
    /// 最近 `max` 条，时间倒序（后进先出）。
    pub fn recent(&self, max: usize) -> Vec<LogEntry> {
        let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        inner
            .iter()
            .rev()
            .take(max)
            .map(|(_, e)| e.clone())
            .collect()
    }
    /// 按 execution_id 过滤，时间倒序，最多 `max` 条。
    pub fn by_execution(&self, execution_id: Uuid, max: usize) -> Vec<LogEntry> {
        let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        inner
            .iter()
            .rev()
            .filter(|(_, e)| e.execution_id == Some(execution_id))
            .take(max)
            .map(|(_, e)| e.clone())
            .collect()
    }
    pub fn has_code(&self, code: &str) -> bool {
        let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        inner.iter().any(|(_, e)| e.code == code)
    }
    pub fn snapshot(&self) -> Vec<LogEntry> {
        let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        inner.iter().map(|(_, e)| e.clone()).collect()
    }
    pub fn last_seq(&self) -> u64 {
        self.seq.load(Ordering::Relaxed)
    }
    /// 自 `since` 之后的增量条目（含各自 seq），按 seq 升序。
    /// 桥接任务轮询用：`drain_since(last_seq)` 只取新条目。
    pub fn drain_since(&self, since: u64) -> Vec<(u64, LogEntry)> {
        let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        inner.iter().filter(|(s, _)| *s > since).cloned().collect()
    }
}

// ---- tracing Layer ----
pub struct LogBridgeLayer {
    pub buffer: Arc<LogBuffer>,
}

/// 从 tracing 事件 fields 提取日志环字段（code/message/ids/duration_ms）。
struct FieldExtractor {
    code: Option<String>,
    message: Option<String>,
    batch_id: Option<String>,
    file_id: Option<String>,
    execution_id: Option<String>,
    node_id: Option<String>,
    duration_ms: Option<u64>,
}

impl Visit for FieldExtractor {
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        match field.name() {
            "code" => self.code = Some(value.into()),
            "message" => self.message = Some(value.into()),
            "batch_id" => self.batch_id = Some(value.into()),
            "file_id" => self.file_id = Some(value.into()),
            "execution_id" => self.execution_id = Some(value.into()),
            "node_id" => self.node_id = Some(value.into()),
            _ => {}
        }
    }
    fn record_u64(&mut self, field: &tracing::field::Field, value: u64) {
        if field.name() == "duration_ms" {
            self.duration_ms = Some(value);
        }
    }
    fn record_i64(&mut self, field: &tracing::field::Field, value: i64) {
        if field.name() == "duration_ms" {
            self.duration_ms = Some(value as u64);
        }
    }
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        match field.name() {
            "code" => self.code = Some(format!("{value:?}").trim_matches('"').into()),
            "message" => self.message = Some(format!("{value:?}").trim_matches('"').into()),
            "batch_id" => self.batch_id = Some(format!("{value:?}")),
            "file_id" => self.file_id = Some(format!("{value:?}")),
            "execution_id" => self.execution_id = Some(format!("{value:?}")),
            "node_id" => self.node_id = Some(format!("{value:?}")),
            _ => {}
        }
    }
}

impl<S: Subscriber> Layer<S> for LogBridgeLayer {
    fn on_event(&self, event: &Event<'_>, _ctx: tracing_subscriber::layer::Context<'_, S>) {
        let mut f = FieldExtractor {
            code: None,
            message: None,
            batch_id: None,
            file_id: None,
            execution_id: None,
            node_id: None,
            duration_ms: None,
        };
        event.record(&mut f);
        let code = f.code.unwrap_or_else(|| "event".into());
        let level = match *event.metadata().level() {
            tracing::Level::ERROR => LogLevel::Error,
            tracing::Level::WARN => LogLevel::Warn,
            _ => LogLevel::Info,
        };
        let msg = f
            .message
            .clone()
            .or_else(|| Some(event.metadata().target().to_string()))
            .unwrap_or_default();
        let parse_id = |s: &Option<String>| s.as_ref().and_then(|v| Uuid::parse_str(v).ok());
        self.buffer.push(LogEntry {
            ts: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64,
            level,
            code,
            message: msg,
            batch_id: parse_id(&f.batch_id),
            file_id: parse_id(&f.file_id),
            execution_id: parse_id(&f.execution_id),
            node_id: parse_id(&f.node_id),
            duration_ms: f.duration_ms,
        });
    }
}

/// 组合安装：现有 fmt/json layer 与日志桥并存（在 logging.rs 使用）。
pub fn with_log_bridge<S>(buffer: Arc<LogBuffer>) -> impl Layer<S>
where
    S: Subscriber,
{
    LogBridgeLayer { buffer }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

/// 从 `BatchScheduler.on_log` 的 `(code, fields_json)` 转换 LogEntry（T4b）。
/// fields 为 JSON：code/level/message/batch_id/file_id/duration_ms 均可能带；
/// ts=now；execution_id/node_id 无来源（batch 任务不携带）。
pub fn log_entry_from_batch_log(code: &str, fields: serde_json::Value) -> LogEntry {
    let level = fields
        .get("level")
        .and_then(|v| v.as_str())
        .map(|s| match s {
            "error" => LogLevel::Error,
            "warn" => LogLevel::Warn,
            "success" => LogLevel::Success,
            _ => LogLevel::Info,
        })
        .unwrap_or(LogLevel::Info);
    let parse_id = |k: &str| {
        fields
            .get(k)
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok())
    };
    let entry_code = fields
        .get("code")
        .and_then(|v| v.as_str())
        .unwrap_or(code)
        .to_string();
    LogEntry {
        ts: now_ms(),
        level,
        code: entry_code.clone(),
        message: fields
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or(&entry_code)
            .to_string(),
        batch_id: parse_id("batch_id"),
        file_id: parse_id("file_id"),
        execution_id: None,
        node_id: None,
        duration_ms: fields.get("duration_ms").and_then(|v| v.as_u64()),
    }
}

/// 桥接任务：每 200ms 增量读取日志环，将新条目作为
/// `app_event`（`{ kind: "log_entry", entry }`）推送到前端。
///
/// 必须在 tauri 应用 setup 阶段调用（此时才有 AppHandle）；
/// 任务在 tokio runtime 上常驻运行，随进程退出。
#[cfg(feature = "tauri-backend")]
pub fn spawn_log_bridge(app: tauri::AppHandle, buffer: Arc<LogBuffer>) {
    use tauri::Emitter;
    tokio::spawn(async move {
        let mut last_seq = buffer.last_seq();
        let mut interval = tokio::time::interval(std::time::Duration::from_millis(200));
        loop {
            interval.tick().await;
            for (seq, entry) in buffer.drain_since(last_seq) {
                last_seq = seq;
                let _ = app.emit("app_event", crate::AppEvent::LogEntry { entry });
            }
        }
    });
}

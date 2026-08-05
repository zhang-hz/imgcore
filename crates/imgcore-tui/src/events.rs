use crate::log_buffer::LogEntry;
use imgcore_tasks::progress::FileStatus;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct StageInfo {
    pub name: String,
    pub state: String,
    pub progress: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AppEvent {
    BatchProgress {
        batch_id: Uuid,
        /// 真实状态（running/paused/completed/cancelled——来自调度器进度
        /// 消息，修复前硬编码 "running" 且无终态事件）。
        state: String,
        done: u32,
        total: u32,
        success: u32,
        failed: u32,
        current_file: Option<String>,
        stages: Vec<StageInfo>,
        /// 批启动以来的真实秒数（修复前恒为 0）。
        elapsed_sec: u64,
        /// 线性外推剩余秒数；终态为 null（修复前恒为 null）。
        eta_sec: Option<u64>,
        /// 逐文件完成状态快照（file_id → done/failed；运行中逐步填充，
        /// 终态消息完整）。前端据此真实标注队列项。
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        item_statuses: Vec<FileStatus>,
        /// spec §16：进度事件间新落环的日志增量
        /// （与 preview_updated.logs 同契约；无增量时省略字段）。
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        logs: Vec<LogEntry>,
    },
    PreviewUpdated {
        node_id: Uuid,
        image_id: Uuid,
        status: String,
        image_url: Option<String>,
        /// spec §16：自上次 preview_updated 以来新落环的日志增量
        /// （与 batch_progress.logs 同契约；无增量时省略字段）。
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        logs: Vec<LogEntry>,
    },
    ThumbnailReady {
        file_id: Uuid,
        size: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        image_url: Option<String>,
    },
    LogError {
        file_id: Option<Uuid>,
        error: String,
        severity: String,
        timestamp: i64,
    },
    StateChanged {
        state_kind: String,
    },
    SettingsChanged,
    LogEntry {
        entry: LogEntry,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log_buffer::{LogEntry, LogLevel};

    /// 构造一个最小 BatchProgress 事件（logs/item_statuses 空 → 序列化省略）。
    fn base_event() -> AppEvent {
        AppEvent::BatchProgress {
            batch_id: Uuid::new_v4(),
            state: "completed".into(),
            done: 2,
            total: 2,
            success: 2,
            failed: 0,
            current_file: None,
            stages: vec![StageInfo {
                name: "write".into(),
                state: "done".into(),
                progress: 1.0,
            }],
            elapsed_sec: 3,
            eta_sec: None,
            item_statuses: vec![],
            logs: vec![],
        }
    }

    #[test]
    fn batch_progress_serializes_tagged_contract() {
        // 事件契约（spec §16）：tagged enum `kind` + snake_case 字段名
        let v = serde_json::to_value(base_event()).unwrap();
        assert_eq!(v["kind"], "batch_progress");
        assert_eq!(v["state"], "completed");
        assert_eq!(v["elapsed_sec"], 3);
        assert_eq!(v["total"], 2);
        assert_eq!(v["stages"][0]["name"], "write");
        assert!(
            v.get("logs").is_none(),
            "空 logs 增量应省略字段（与 preview_updated 同契约）"
        );
        assert!(
            v.get("item_statuses").is_none(),
            "空 item_statuses 应省略字段"
        );
    }

    #[test]
    fn batch_progress_serializes_logs_and_item_statuses() {
        // 运行中消息：日志增量（spec §16）+ 逐项状态快照
        let ev = AppEvent::BatchProgress {
            batch_id: Uuid::new_v4(),
            state: "running".into(),
            done: 1,
            total: 2,
            success: 1,
            failed: 0,
            current_file: Some("f1".into()),
            stages: vec![],
            elapsed_sec: 1,
            eta_sec: Some(5),
            item_statuses: vec![FileStatus {
                file_id: Uuid::new_v4(),
                status: "done".into(),
            }],
            logs: vec![LogEntry {
                ts: 1_000,
                level: LogLevel::Info,
                code: "write_done".into(),
                message: "ok".into(),
                batch_id: None,
                file_id: None,
                execution_id: None,
                node_id: None,
                duration_ms: None,
            }],
        };
        let v = serde_json::to_value(ev).unwrap();
        assert_eq!(v["state"], "running");
        assert_eq!(v["eta_sec"], 5);
        assert_eq!(v["logs"][0]["code"], "write_done");
        assert_eq!(v["logs"][0]["level"], "info", "LogLevel 应为 lowercase");
        assert_eq!(v["item_statuses"][0]["status"], "done");
        assert_eq!(v["current_file"], "f1");
    }
}

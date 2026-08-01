//! Batch 历史记录类型（T4b：命令层真实化的持久化载体）。
//!
//! `AppState.batch_history: Vec<BatchRecord>` 保留最近 10 条 batch 记录，
//! 由 batch_start/batch_retry 写入、batch_status/batch_params 读取。

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemRecord {
    pub file_id: Uuid,
    pub file_name: String,
    /// queued|processing|done|failed|cancelled
    pub status: String,
    pub error: Option<String>,
    pub output_path: Option<PathBuf>,
    pub retries: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchRecord {
    pub batch_id: Uuid,
    pub preset_id: Uuid,
    pub output_dir: PathBuf,
    pub file_ids: Vec<Uuid>,
    /// epoch millis
    pub started_at: i64,
    /// running|paused|completed|cancelled
    pub state: String,
    pub items: Vec<ItemRecord>,
    /// 本批为第几次重试（0 = 原始批次）
    pub retries: u32,
    /// 本批生效参数（batch_params 返回最近一条）
    pub params: BatchProcessParams,
}

/// 生效的批处理参数（与 `imgcore_tui::commands::batch` 的历史输入一致）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchProcessParams {
    pub concurrency: u32,
    pub retry_count: u32,
    pub retry_delay_sec: u32,
    pub on_error: String,
}

impl Default for BatchProcessParams {
    fn default() -> Self {
        Self {
            concurrency: 4,
            retry_count: 3,
            retry_delay_sec: 5,
            on_error: "pause".into(),
        }
    }
}

/// 保留最近 10 条（spec §9：history 上限）。
pub fn cap_history(history: &mut Vec<BatchRecord>) {
    while history.len() > 10 {
        history.remove(0);
    }
}

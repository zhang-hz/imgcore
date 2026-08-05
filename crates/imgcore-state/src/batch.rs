//! Batch 历史记录类型（T4b：命令层真实化的持久化载体）。
//!
//! `AppState.batch_history: Vec<BatchRecord>` 保留最近 10 条 batch 记录，
//! 由 batch_start/batch_retry 写入、batch_status/batch_params 读取。

use imgcore_dag::persistence::PersistedGraph;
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
    /// running|paused|completed|cancelled|error
    pub state: String,
    pub items: Vec<ItemRecord>,
    /// 本批为第几次重试（0 = 原始批次）
    pub retries: u32,
    /// 本批生效参数（batch_params 返回最近一条）
    pub params: BatchProcessParams,
    /// 批次结束时刻（epoch millis）：批结束后 elapsed 计算依据。
    /// Option 旧状态文件缺失时反序列化为 None（持久化兼容）。
    pub finished_at: Option<i64>,
    /// 调度时的 preset 图快照（派生批 preset_id=nil 时 batch_retry 的
    /// 重派生依据——重试用记录的图而非调用时刻的 active_pipeline）。
    pub preset_graph: Option<PersistedGraph>,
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

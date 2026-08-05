use serde::Serialize;
use tokio::sync::broadcast;
use uuid::Uuid;

/// 逐文件状态（progress 消息携带：batch_status 按 file_id 真实标注逐项
/// 状态——并行完成顺序与索引无关，索引序推导在并发下失真）。
#[derive(Debug, Clone, Serialize)]
pub struct FileStatus {
    pub file_id: Uuid,
    /// done|failed
    pub status: String,
}

/// 批处理状态（progress 消息携带；运行中逐文件发送为 running/paused，
/// 终端状态（completed/cancelled）由调度器在 run 结束时发送——前端事件
/// 状态机据此复位 isRunning，修复审计 F10 的"无终态事件"）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BatchProgressState {
    Running,
    Paused,
    Completed,
    Cancelled,
}

impl BatchProgressState {
    /// 状态字符串值（与 serde 命名一致，供事件载荷使用）。
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct BatchProgress {
    pub batch_id: Uuid,
    /// 真实状态（running/paused 逐文件发送；completed/cancelled 终态由
    /// run 结束时发送——修复前载荷硬编码 "running"）。
    pub state: BatchProgressState,
    pub done: usize,
    pub total: usize,
    pub current_file: Option<Uuid>,
    pub success: usize,
    pub failed: usize,
    /// 已完结文件的逐项状态快照（file_id → done/failed）。
    pub item_statuses: Vec<FileStatus>,
    /// 批次启动以来的毫秒数（前端 elapsed_sec = elapsed_ms / 1000）。
    pub elapsed_ms: u64,
    /// 线性外推剩余毫秒数（done>0 && done<total 时 Some；终端状态为 None）。
    pub eta_ms: Option<u64>,
}

/// 进度通道（broadcast：多个订阅者；sender 可克隆——BatchScheduler::run
/// 需在 par_iter 闭包内逐文件发送实时进度）。
#[derive(Clone)]
pub struct ProgressChannel {
    tx: broadcast::Sender<BatchProgress>,
}

impl ProgressChannel {
    pub fn new(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity);
        Self { tx }
    }
    pub fn send(&self, p: BatchProgress) {
        let _ = self.tx.send(p);
    }
    pub fn subscribe(&self) -> broadcast::Receiver<BatchProgress> {
        self.tx.subscribe()
    }
}

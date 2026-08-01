use serde::Serialize;
use tokio::sync::broadcast;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct BatchProgress {
    pub batch_id: Uuid,
    pub done: usize,
    pub total: usize,
    pub current_file: Option<Uuid>,
    pub success: usize,
    pub failed: usize,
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

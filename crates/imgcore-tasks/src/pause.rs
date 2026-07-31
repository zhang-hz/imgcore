use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// 批处理暂停令牌（文件粒度：当前文件完成后暂停新任务启动）。
#[derive(Clone, Default)]
pub struct PauseToken(Arc<AtomicBool>);
impl PauseToken {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn pause(&self) {
        self.0.store(true, Ordering::Release);
    }
    pub fn resume(&self) {
        self.0.store(false, Ordering::Release);
    }
    pub fn is_paused(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

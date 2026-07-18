use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::errors::OpError;

/// Alias for results that use [`OpError`].
pub type OpContextResult<T> = Result<T, OpError>;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect { pub x: u32, pub y: u32, pub width: u32, pub height: u32 }

#[derive(Clone)]
pub struct OpContext {
    pub thread_pool: Arc<rayon::ThreadPool>,
    pub roi: Option<Rect>,
    pub cancel: CancelToken,
}

impl std::fmt::Debug for OpContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpContext")
            .field("roi", &self.roi)
            .field("cancel_is_set", &self.cancel.is_cancelled())
            .finish()
    }
}

impl OpContext {
    pub fn new() -> OpContextResult<Self> {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(0)
            .build()
            .map_err(|e| OpError::InternalError(format!("rayon pool: {e}")))?;
        Ok(Self {
            thread_pool: Arc::new(pool),
            roi: None,
            cancel: CancelToken::new(),
        })
    }
}

impl Default for OpContext {
    /// 线程池初始化仅在系统异常时才会失败，默认实现中允许 unwrap。
    fn default() -> Self { Self::new().unwrap() }
}

/// 用户中止 / 切换图 时传播。
/// 轻量实现(AtomicBool);算子内每 N 像素检查一次。
#[derive(Clone)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
}

impl CancelToken {
    pub fn new() -> Self {
        Self { flag: Arc::new(AtomicBool::new(false)) }
    }
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::Acquire)
    }
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::Release);
    }
    pub fn reset(&self) {
        self.flag.store(false, Ordering::Release);
    }
}

impl Default for CancelToken {
    fn default() -> Self { Self::new() }
}

/// 内置 progress 回调(简单 rate-limited)。
pub type ProgressFn = Box<dyn Fn(f32) + Send + Sync>;

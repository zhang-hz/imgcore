use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::errors::OpError;

/// 算子上下文相关操作的结果类型，包装了 [`OpError`]。
pub type OpContextResult<T> = Result<T, OpError>;

/// 矩形区域定义，表示图像上的感兴趣区域（ROI）。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    /// 矩形左上角的 x 坐标。
    pub x: u32,
    /// 矩形左上角的 y 坐标。
    pub y: u32,
    /// 矩形宽度。
    pub width: u32,
    /// 矩形高度。
    pub height: u32,
}

/// 算子执行上下文，包含线程池、感兴趣区域和取消令牌。
#[derive(Clone)]
pub struct OpContext {
    /// 算子使用的线程池，用于并行计算。
    pub thread_pool: Arc<rayon::ThreadPool>,
    /// 可选的感兴趣区域（ROI），为 `None` 表示处理整张图像。
    pub roi: Option<Rect>,
    /// 取消令牌，用于传播用户中止或切换图等信号。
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
    /// 创建一个新的 `OpContext` 实例。
    ///
    /// 线程池为单线程的占位配置（audit F22 修正：`num_threads(0)` 实际由
    /// rayon 自动选择 CPU 数——每图执行每节点各建一个全 CPU 线程池，且该池
    /// 当前不被任何算子直接使用）。算子内部并行由任务层受限并发统一管理
    /// （imgcore-tasks::parallel，COW 与并发上限，P2-D），此处最小化资源占用。
    /// 如果线程池构建失败，返回 [`OpError::InternalError`]。
    pub fn new() -> OpContextResult<Self> {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .map_err(|e| OpError::internal_msg(format!("rayon pool: {e}")))?;
        Ok(Self {
            thread_pool: Arc::new(pool),
            roi: None,
            cancel: CancelToken::new(),
        })
    }
}

impl Default for OpContext {
    /// 线程池初始化仅在系统异常时才会失败，默认实现中允许 unwrap。
    fn default() -> Self {
        Self::new().unwrap()
    }
}

/// 用户中止 / 切换图 时传播。
/// 轻量实现(AtomicBool);算子内每 N 像素检查一次。
#[derive(Clone)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
}

impl CancelToken {
    /// 创建新的取消令牌，初始状态为未取消。
    pub fn new() -> Self {
        Self {
            flag: Arc::new(AtomicBool::new(false)),
        }
    }
    /// 检查是否已收到取消信号。
    ///
    /// 使用 `Acquire` 内存序保证跨线程可见性。
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::Acquire)
    }
    /// 发送取消信号，所有持有此令牌副本的线程都将检测到取消。
    ///
    /// 使用 `Release` 内存序保证跨线程可见性。
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::Release);
    }
    /// 重置取消信号为未取消状态，用于令牌复用场景。
    ///
    /// 使用 `Release` 内存序保证跨线程可见性。
    pub fn reset(&self) {
        self.flag.store(false, Ordering::Release);
    }
}

impl Default for CancelToken {
    fn default() -> Self {
        Self::new()
    }
}

/// 内置 progress 回调(简单 rate-limited)。
pub type ProgressFn = Box<dyn Fn(f32) + Send + Sync>;
